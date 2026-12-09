//! The message cursor: a highlight on one message on screen, which j and k
//! move one message at a time, as in ~/repos/vimcord. It moves over the rows
//! the message list drew last (`drawn-messages`), oldest first. When it
//! reaches the top or bottom row, which may be cut off, the list scrolls a
//! nudge so the row shows whole. gg and G scroll to an end and take the first
//! or last row, and the scroll keys keep it on a row on screen. H, M and L
//! put it on the top, middle or bottom row; zt, zz and zb scroll its row to
//! the top, middle or bottom, by an estimate where Phoenix cannot tell
//! where the row is drawn. Where the
//! host draws no cursor or cannot scroll by a share of a page, the keys page
//! as before.

use std::cell::{
   Cell,
   RefCell,
};

use crate::{
   cursor_steps::{
      Along,
      Landing,
      Rows,
      landing,
      nearest,
   },
   keymap::{
      JUMP_PAGES,
      Mode,
      Move,
      Spot,
      align_pages,
      screen_row,
   },
   sunbird::plugin::{
      host::{
         defer,
         sleep,
      },
      log::{
         Level,
         write,
      },
      ui::{
         ListSpot,
         Mounted,
         Shortcut,
         align_message,
         drawn_messages,
         scroll_list,
         send_key,
         show_message_cursor,
      },
   },
};

/// The cursor's color, 0xAARRGGBB: the blue of the NORMAL block on the
/// status bar.
const COLOR: u32 = 0xFF_61_AF_EF;

/// How far the list scrolls when the cursor reaches a row at its top or
/// bottom edge, in Page Down's steps.
const NUDGE_PAGES: f64 = 0.2;

/// Pages that reach the top or bottom of any list.
const END_PAGES: f64 = 1e6;

/// The deferred tag of the wait for the list to draw after a scroll.
pub const SETTLE_TAG: u32 = 300;

/// How long the list takes to draw after a nudge or a scroll: a few frames.
const SETTLE_MS: u32 = 60;

/// After gg and G: the list jumps to an end, and gg's end may load older
/// messages.
const END_SETTLE_MS: u32 = 150;

/// Where the cursor goes once the list has drawn after a scroll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Then {
   /// Rows on from a row, for j and k (see [`crate::cursor_steps`]).
   Along(Rows),
   /// The oldest row on screen.
   First,
   /// The newest row on screen.
   Last,
   /// Stays, or comes to the nearest row on screen when scrolled off.
   Stay,
   /// Message `id`, once on screen; else up another page, `tries` more
   /// times (`gd`).
   Find { id: u64, tries: u8 },
}

thread_local! {
   /// The message the cursor is on.
   static AT: Cell<Option<u64>> = const { Cell::new(None) };
   /// The highlight drawn on it, dropped in INSERT.
   static SHOWN: RefCell<Option<Mounted>> = const { RefCell::new(None) };
   /// What to do once the list has drawn, for the deferred settle: where to,
   /// and how long to wait.
   static THEN: Cell<Option<(Then, u32)>> = const { Cell::new(None) };
   /// The latest settle's number; an earlier one that wakes does nothing.
   static SETTLES: Cell<u64> = const { Cell::new(0) };
   /// Whether the host refused to draw the cursor, said once in the log.
   static REFUSED: Cell<bool> = const { Cell::new(false) };
}

/// Asks for the rows on screen once, so the host notes them from now on and
/// the first j finds them.
pub fn start() {
   let _ = drawn_messages();
}

/// Moves the cursor or scrolls for `step`'s cursor move.
pub fn go(step: Move) {
   match step {
      Move::Down => along(true),
      Move::Up => along(false),
      Move::Newest => to_end(true),
      Move::Oldest => to_end(false),
      Move::Scroll { amount, down } => {
         let pages = if down { amount.pages() } else { -amount.pages() };
         if scroll(pages) {
            settle(Then::Stay, SETTLE_MS);
         } else {
            page(down, 1);
         }
      },
      Move::Screen(spot) => to_screen_row(spot),
      Move::Align(spot) => align(spot),
   }
}

/// `H`, `M`, `L`: the cursor to the top, middle or bottom row on screen,
/// without scrolling.
fn to_screen_row(spot: Spot) {
   let drawn = drawn_messages();
   if drawn.is_empty() || REFUSED.get() {
      return;
   }
   put(drawn[screen_row(drawn.len(), spot)]);
}

/// `zt`, `zz`, `zb`: scrolls the cursor's message to the top, middle or
/// bottom of the screen, from where Phoenix drew its row
/// (`align-message`), else by an estimate from its place among the rows on
/// screen ([`align_pages`]). The cursor stays on it. With no cursor on
/// screen it does nothing, as there is no message to scroll.
fn align(spot: Spot) {
   let drawn = drawn_messages();
   let Some((id, here)) = AT
      .get()
      .and_then(|id| Some((id, drawn.iter().position(|&row| row == id)?)))
   else {
      return;
   };
   let at = match spot {
      Spot::Top => ListSpot::Top,
      Spot::Middle => ListSpot::Middle,
      Spot::Bottom => ListSpot::Bottom,
   };
   if align_message(id, at).is_ok() || scroll(align_pages(here, drawn.len(), spot)) {
      settle(Then::Stay, SETTLE_MS);
   }
}

/// The message the cursor is drawn on, while its row is on screen: what the
/// message keys act on.
pub fn at() -> Option<u64> {
   let id = AT.get()?;
   if SHOWN.with_borrow(Option::is_none) {
      return None;
   }
   drawn_messages().contains(&id).then_some(id)
}

/// Puts the cursor on message `id`: at once when its row is on screen,
/// else after scrolling up a page at a time, at most [`FIND_PAGES`] times,
/// and a toast says so when it is not found then.
pub fn go_to(id: u64) {
   if drawn_messages().contains(&id) {
      put(id);
      return;
   }
   find_further(id, FIND_PAGES);
}

/// How many pages `gd` scrolls up looking for the replied-to message.
const FIND_PAGES: u8 = 10;

/// One page up and another look for `id`, with `tries` pages left.
fn find_further(id: u64, tries: u8) {
   if tries == 0 || !scroll(-1.0) {
      crate::sunbird::plugin::ui::toast("The message it replies to is not loaded nearby");
      return;
   }
   settle(Then::Find { id, tries: tries - 1 }, END_SETTLE_MS);
}

/// Shows the cursor in NORMAL and takes it down in INSERT.
pub fn show_for(mode: Mode) {
   if mode == Mode::Insert {
      SHOWN.set(None);
   } else if let Some(id) = AT.get() {
      put(id);
   }
}

/// One message down or up, as [`crate::cursor_steps::along`] says.
fn along(down: bool) {
   // Without a cursor drawn, j and k page as before.
   if REFUSED.get() {
      page(down, 1);
      return;
   }
   let pending = match THEN.get() {
      Some((Then::Along(rows), _)) => Some(rows),
      _ => None,
   };
   match crate::cursor_steps::along(&drawn_messages(), AT.get(), pending, down) {
      Along::Page => page(down, 1),
      Along::Put { id, nudge } => {
         if !moved(down, id) {
            page(down, 1);
         } else if nudge {
            scroll(nudge_pages(down));
         }
      },
      // Where the list cannot scroll by a share of a page, it pages.
      Along::Wait(rows) => {
         if scroll(nudge_pages(down)) {
            settle(Then::Along(rows), SETTLE_MS);
         } else {
            page(down, 1);
         }
      },
      Along::Recheck(rows) => settle(Then::Along(rows), SETTLE_MS),
      // The settle under way takes the row too, when it wakes.
      Along::Count(rows) => {
         if let Some((_, ms)) = THEN.get() {
            THEN.set(Some((Then::Along(rows), ms)));
         }
      },
   }
}

/// A nudge's pages down, or up.
fn nudge_pages(down: bool) -> f64 {
   if down { NUDGE_PAGES } else { -NUDGE_PAGES }
}

/// Puts the cursor on message `id` for a j (`down`) or k, and logs it for
/// vimcord-check's walk. False when the host refuses to draw it.
fn moved(down: bool, id: u64) -> bool {
   write(Level::Info, &format!("message cursor: {} on {id}", if down { "j" } else { "k" }));
   put(id)
}

/// To the newest or the oldest message.
fn to_end(down: bool) {
   if scroll(if down { END_PAGES } else { -END_PAGES }) {
      settle(if down { Then::Last } else { Then::First }, END_SETTLE_MS);
   } else {
      page(down, JUMP_PAGES);
   }
}

/// Puts the cursor on message `id` and draws it, unless in INSERT. False
/// when the host refuses to draw it.
fn put(id: u64) -> bool {
   AT.set(Some(id));
   if crate::press::mode() == Mode::Insert {
      return true;
   }
   match show_message_cursor(id, COLOR) {
      Ok(shown) => {
         // The new one is drawn before the old one goes, so it never blinks.
         SHOWN.set(Some(shown));
         true
      },
      Err(err) => {
         if !REFUSED.replace(true) {
            write(Level::Info, &format!("no message cursor on this build: {}", err.name()));
         }
         false
      },
   }
}

/// Scrolls the list by `pages`; false when the host cannot.
fn scroll(pages: f64) -> bool {
   scroll_list(pages).is_ok()
}

/// Sends Page Down or Page Up `times` times, where the host cannot scroll by
/// a share of a page.
fn page(down: bool, times: usize) {
   let shortcut = Shortcut {
      key:   if down { "PageDown" } else { "PageUp" }.to_owned(),
      ctrl:  false,
      shift: false,
      alt:   false,
   };
   for _ in 0..times {
      if let Err(err) = send_key(&shortcut) {
         write(Level::Warn, &format!("cannot send {}: {}", shortcut.key, err.name()));
         return;
      }
   }
}

/// Waits `ms` for the list to draw, then moves the cursor as `then` says.
/// A later key's wait replaces this one; a j or k during a wait of theirs
/// only counts on it ([`Along::Count`]).
fn settle(then: Then, ms: u32) {
   THEN.set(Some((then, ms)));
   let number = SETTLES.get().wrapping_add(1);
   SETTLES.set(number);
   defer(SETTLE_TAG, number);
}

/// The deferred side of [`settle`], when `tag` is its tag; `number` is the
/// settle's.
pub async fn settled(tag: u32, number: u64) {
   if tag != SETTLE_TAG {
      return;
   }
   let Some((_, ms)) = THEN.get() else {
      return;
   };
   sleep(ms).await;
   // A later key's settle came meanwhile and does the move instead.
   if SETTLES.get() != number {
      return;
   }
   let Some((then, _)) = THEN.take() else {
      return;
   };
   let drawn = drawn_messages();
   if let Then::Along(wait) = then {
      land(&drawn, wait);
      return;
   }
   if drawn.is_empty() {
      return;
   }
   let here = AT.get().and_then(|id| drawn.iter().position(|&row| row == id));
   let last = drawn.len() - 1;
   let id = match (then, here) {
      (Then::First, _) => drawn[0],
      (Then::Last, _) => drawn[last],
      (Then::Along(_), _) => return,
      (Then::Stay, Some(here)) => drawn[here],
      (Then::Stay, None) => nearest(&drawn, AT.get()),
      (Then::Find { id, .. }, _) if drawn.contains(&id) => id,
      (Then::Find { id, tries }, _) => {
         find_further(id, tries);
         return;
      },
   };
   if Some(id) != AT.get() || SHOWN.with_borrow(Option::is_none) {
      put(id);
   }
}

/// Ends a j or k's wait on the rows `drawn` now: the cursor lands, and what
/// is left scrolls a nudge and waits again, or looks again
/// ([`crate::cursor_steps::landing`]).
fn land(drawn: &[u64], wait: Rows) {
   let down = wait.rows >= 0;
   match landing(drawn, wait) {
      None => {},
      Some(Landing::Put(id)) => {
         if Some(id) != AT.get() || SHOWN.with_borrow(Option::is_none) {
            moved(down, id);
         }
      },
      Some(Landing::Further(id, rest)) => {
         if Some(id) != AT.get() {
            moved(down, id);
         }
         if scroll(nudge_pages(rest.rows > 0)) {
            settle(Then::Along(rest), SETTLE_MS);
         }
      },
      Some(Landing::Recheck(again)) => settle(Then::Along(again), SETTLE_MS),
   }
}
