//! Scrolls by any share of a page, for `ui.scroll-list`
//! ([`phoenix_sigs::locate::page_scroll`]), and puts a row at the top,
//! middle or bottom, for `ui.align-message`.
//!
//! Discord's page scroll moves its list `direction × 0.9` viewports and clamps
//! the target to the list's ends, `direction` being ±1 for Page Down and
//! Page Up. A scroll here queues its share of a page and presses Page Down or
//! Page Up, and the detour on the page scroll multiplies `direction` by the
//! oldest share queued. So a fifth scrolls a fifth of a page, and a huge share
//! lands on the top or the bottom, through Discord's own scroll and its
//! loading of older messages. An align queues the row and presses Page Down;
//! the detour works its share out there, from where the row was last drawn
//! ([`crate::row_place`]) and the list's bounds the page scroll reads. Linux
//! only, like the locator.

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
   ListSpot,
   SentKey,
   UiRefusal,
};
use phoenix_sigs::locate::page_scroll;

/// `(&list, &handle, animate, &mut Window, &mut App, direction) -> f64`.
type PageScrollFn = unsafe extern "C" fn(usize, usize, usize, usize, usize, f64) -> f64;

/// `(&mut Bounds<Pixels>, &handle)`: the list's visible area in the window.
type BoundsFn = unsafe extern "C" fn(*mut [f32; 4], usize) -> *mut [f32; 4];

/// A share whose key press has not reached the page scroll by now never
/// will, so it is dropped rather than scaling a later Page Down.
const STALE: Duration = Duration::from_secs(1);

/// The share of the viewport a page scrolls.
const PAGE: f64 = 0.9;

static ORIGINAL: OnceLock<PageScrollFn> = OnceLock::new();

static BOUNDS: OnceLock<BoundsFn> = OnceLock::new();

/// What a queued Page Down or Page Up does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Share {
   /// Scrolls this share of a page, the key giving the way.
   Pages(f64),
   /// Scrolls message `message`'s row to `spot`.
   Align { message: u64, spot: ListSpot },
}

/// The scrolls queued, oldest first, with when each was queued.
static SHARES: Mutex<VecDeque<(Share, Instant)>> = Mutex::new(VecDeque::new());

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
   match found.bounds {
      Some(bounds) => {
         // SAFETY: `sigs` found it as the page scroll's first call, made with
         // an out pointer and the page scroll's own handle.
         let _ = BOUNDS.set(unsafe { std::mem::transmute::<usize, BoundsFn>(bounds) });
      },
      None => log::warn!("list scroll: the list's bounds read was not found, align-message is off"),
   }
}

/// The most of Page Down's step that counts as a nudge: some of the rows on
/// screen stay on it.
const NUDGE: f64 = 0.8;

/// Scrolls the list Page Down scrolls by `pages` of its step, up when
/// negative.
pub fn scroll(pages: f64) -> Result<(), UiRefusal> {
   if ORIGINAL.get().is_none() {
      return Err(UiRefusal::NotFoundInThisBuild);
   }
   if pages == 0.0 || !pages.is_finite() {
      return Ok(());
   }
   press(Share::Pages(pages.abs()), pages > 0.0)
}

/// Scrolls the list Page Down scrolls so message `message`'s row sits at
/// `spot`, when it is the message cursor's row and was drawn.
pub fn align(message: u64, spot: ListSpot) -> Result<(), UiRefusal> {
   if ORIGINAL.get().is_none() || BOUNDS.get().is_none() {
      return Err(UiRefusal::NotFoundInThisBuild);
   }
   if crate::row_place::bounds(message).is_none() {
      return Err(UiRefusal::Failed);
   }
   press(Share::Align { message, spot }, true)
}

/// Queues `share` and presses Page Down, or Page Up when not `down`.
fn press(share: Share, down: bool) -> Result<(), UiRefusal> {
   let mut shares = SHARES.lock().unwrap_or_else(PoisonError::into_inner);
   shares.push_back((share, Instant::now()));
   drop(shares);
   let key = SentKey {
      key:   if down { "PageDown" } else { "PageUp" }.to_owned(),
      ctrl:  false,
      shift: false,
      alt:   false,
   };
   crate::shortcuts::linux::send_key(&key).inspect_err(|_| {
      SHARES.lock().unwrap_or_else(PoisonError::into_inner).pop_back();
   })
}

/// The oldest share still due at `now`, taken off the queue; stale ones go.
fn take_share(shares: &mut VecDeque<(Share, Instant)>, now: Instant) -> Option<Share> {
   while let Some((share, at)) = shares.pop_front() {
      if now.saturating_duration_since(at) <= STALE {
         return Some(share);
      }
   }
   None
}

/// The pages down that put a row drawn at `row` at `spot` of a list whose
/// visible area is `list`, both `[x, y, width, height]` in window pixels:
/// negative scrolls up. `None` for a list with no height.
fn align_pages(row: [f32; 4], list: [f32; 4], spot: ListSpot) -> Option<f64> {
   let [_, top, _, height] = row.map(f64::from);
   let [_, list_top, _, list_height] = list.map(f64::from);
   if list_height <= 0.0 || !list_height.is_finite() {
      return None;
   }
   let past = match spot {
      ListSpot::Top => top - list_top,
      ListSpot::Middle => height.mul_add(0.5, top) - list_height.mul_add(0.5, list_top),
      ListSpot::Bottom => (top + height) - (list_top + list_height),
   };
   Some(past / (PAGE * list_height))
}

/// The pages down an align takes, from where its row was last drawn and the
/// bounds of the list `handle` is: none when either is unknown.
fn align_share(handle: usize, message: u64, spot: ListSpot) -> f64 {
   let (Some(row), Some(read)) = (crate::row_place::bounds(message), BOUNDS.get()) else {
      return 0.0;
   };
   let mut list = [0.0_f32; 4];
   // SAFETY: the page scroll's own first call, with its own handle, on the
   // UI thread inside the page scroll.
   unsafe { read(&raw mut list, handle) };
   let pages = align_pages(row, list, spot).unwrap_or(0.0);
   log::info!("list scroll: align {spot:?}, row {row:?} in list {list:?}: {pages:.3} pages");
   pages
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
   // Page Down's `direction` is the way down whichever way the list counts.
   let direction = match share {
      Some(Share::Pages(share)) => direction * share,
      Some(Share::Align { message, spot }) => direction * align_share(handle, message, spot),
      None => direction,
   };
   // A share of a page leaves rows of the screen before on it.
   let nudge = matches!(share, Some(Share::Pages(share)) if share <= NUDGE);
   crate::message_cursor::list_moved(nudge);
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
      let mut shares = VecDeque::from([(Share::Pages(0.2), now), (Share::Pages(1e6), now)]);
      assert_eq!(take_share(&mut shares, now), Some(Share::Pages(0.2)));
      assert_eq!(take_share(&mut shares, now), Some(Share::Pages(1e6)));
      assert_eq!(take_share(&mut shares, now), None);
   }

   #[test]
   fn a_stale_share_is_dropped() {
      let then = Instant::now();
      let now = then + Duration::from_secs(2);
      let mut shares = VecDeque::from([(Share::Pages(0.2), then), (Share::Pages(0.5), now)]);
      assert_eq!(take_share(&mut shares, now), Some(Share::Pages(0.5)));
      assert!(shares.is_empty());
   }

   /// A list 600 px high, 100 px down the window.
   const LIST: [f32; 4] = [300.0, 100.0, 800.0, 600.0];

   fn pages(row_top: f32, row_height: f32, spot: ListSpot) -> f64 {
      align_pages([300.0, row_top, 800.0, row_height], LIST, spot).unwrap()
   }

   /// `pages` page steps in pixels.
   fn pixels(pages: f64) -> f64 {
      pages * PAGE * 600.0
   }

   #[test]
   fn top_scrolls_the_row_up_to_the_list_top() {
      // A row 400 px down the list goes up 400 px: down the list.
      assert!((pixels(pages(500.0, 50.0, ListSpot::Top)) - 400.0).abs() < 1e-6);
   }

   #[test]
   fn middle_puts_the_row_middle_on_the_list_middle() {
      // The row's middle at 125 px, the list's at 400 px: 275 px up.
      assert!((pixels(pages(100.0, 50.0, ListSpot::Middle)) + 275.0).abs() < 1e-6);
      // Already in the middle: no scroll.
      assert!(pages(375.0, 50.0, ListSpot::Middle).abs() < 1e-9);
   }

   #[test]
   fn bottom_puts_the_row_bottom_on_the_list_bottom() {
      // The row ends at 300 px, the list at 700 px: 400 px up.
      assert!((pixels(pages(250.0, 50.0, ListSpot::Bottom)) + 400.0).abs() < 1e-6);
   }

   #[test]
   fn a_list_with_no_height_is_not_aligned() {
      assert_eq!(align_pages([0.0, 10.0, 1.0, 1.0], [0.0; 4], ListSpot::Middle), None);
   }
}
