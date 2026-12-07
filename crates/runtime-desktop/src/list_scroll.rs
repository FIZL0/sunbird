//! Scrolls by any share of a page, for `ui.scroll-list`
//! ([`phoenix_sigs::locate::page_scroll`]).
//!
//! Discord's page scroll moves its list `direction × 0.9` viewports and clamps
//! the target to the list's ends, `direction` being ±1 for Page Down and
//! Page Up. A scroll here queues its share of a page and presses Page Down or
//! Page Up, and the detour on the page scroll multiplies `direction` by the
//! oldest share queued. So a fifth scrolls a fifth of a page, and a huge share
//! lands on the top or the bottom, through Discord's own scroll and its
//! loading of older messages. Linux only, like the locator.

use std::{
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
use phoenix_runtime::{
   SentKey,
   UiRefusal,
};
use phoenix_sigs::locate::page_scroll;

/// `(&list, &handle, animate, &mut Window, &mut App, direction) -> f64`.
type PageScrollFn = unsafe extern "C" fn(usize, usize, usize, usize, usize, f64) -> f64;

/// A share whose key press has not reached the page scroll by now never
/// will, so it is dropped rather than scaling a later Page Down.
const STALE: Duration = Duration::from_secs(1);

static ORIGINAL: OnceLock<PageScrollFn> = OnceLock::new();

/// The shares of a page queued, oldest first, with when each was queued.
static SHARES: Mutex<VecDeque<(f64, Instant)>> = Mutex::new(VecDeque::new());

/// Hooks the page scroll, from [`crate::prepare`], before Discord's threads
/// run.
pub fn install(image: &Image<'static>, ix: &crate::located::LazyIndex<'_>) {
   let found = match crate::located::get("page_scroll::page_scroll", || {
      page_scroll::page_scroll(ix)
   }) {
      Ok(found) => found,
      Err(err) => {
         log::warn!("list scroll: {err}, scroll-list is off");
         return;
      },
   };
   // SAFETY: runs before Discord's threads, and the detour takes the page
   // scroll's five integer arguments and its `f64` and returns its `f64`.
   let original = unsafe {
      crate::hook::<PageScrollFn>(
         image,
         found.func,
         page_scroll_detour as *const () as usize,
         "list scroll: page scroll hook failed",
      )
   };
   if let Some(original) = original {
      let _ = ORIGINAL.set(original);
      log::info!("list scroll: hooked the page scroll @ {:#x}", found.func);
   }
}

/// Scrolls the list Page Down scrolls by `pages` of its step, up when
/// negative.
pub fn scroll(pages: f64) -> Result<(), UiRefusal> {
   if ORIGINAL.get().is_none() {
      return Err(UiRefusal::NotFoundInThisBuild);
   }
   if pages == 0.0 || !pages.is_finite() {
      return Ok(());
   }
   let mut shares = SHARES.lock().unwrap_or_else(PoisonError::into_inner);
   shares.push_back((pages.abs(), Instant::now()));
   drop(shares);
   let key = SentKey {
      key:   if pages > 0.0 { "PageDown" } else { "PageUp" }.to_owned(),
      ctrl:  false,
      shift: false,
      alt:   false,
   };
   crate::shortcuts::linux::send_key(&key).inspect_err(|_| {
      SHARES.lock().unwrap_or_else(PoisonError::into_inner).pop_back();
   })
}

/// The oldest share still due at `now`, taken off the queue; stale ones go.
fn take_share(shares: &mut VecDeque<(f64, Instant)>, now: Instant) -> Option<f64> {
   while let Some((share, at)) = shares.pop_front() {
      if now.saturating_duration_since(at) <= STALE {
         return Some(share);
      }
   }
   None
}

unsafe extern "C" fn page_scroll_detour(
   list: usize,
   handle: usize,
   animate: usize,
   window: usize,
   app: usize,
   direction: f64,
) -> f64 {
   let share = take_share(
      &mut SHARES.lock().unwrap_or_else(PoisonError::into_inner),
      Instant::now(),
   );
   let direction = share.map_or(direction, |share| direction * share);
   crate::message_cursor::list_moved();
   let original = *ORIGINAL.get().expect("the detour only runs once ORIGINAL is set");
   // SAFETY: the page scroll's own arguments, `direction` scaled.
   unsafe { original(list, handle, animate, window, app, direction) }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn shares_go_oldest_first() {
      let now = Instant::now();
      let mut shares = VecDeque::from([(0.2, now), (1e6, now)]);
      assert_eq!(take_share(&mut shares, now), Some(0.2));
      assert_eq!(take_share(&mut shares, now), Some(1e6));
      assert_eq!(take_share(&mut shares, now), None);
   }

   #[test]
   fn a_stale_share_is_dropped() {
      let then = Instant::now();
      let now = then + Duration::from_secs(2);
      let mut shares = VecDeque::from([(0.2, then), (0.5, now)]);
      assert_eq!(take_share(&mut shares, now), Some(0.5));
      assert!(shares.is_empty());
   }
}
