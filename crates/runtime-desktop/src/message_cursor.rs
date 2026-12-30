//! The message cursor (`ui.show-message-cursor`) and the chat rows on screen
//! (`ui.drawn-messages`), both fed by the `MessageRow::render` detours in
//! [`crate::accessories`].
//!
//! The list draws only the rows on screen. A frame draws its rows back to
//! back, so a run of row renders with no gap longer than [`FRAME_GAP`] and no
//! message twice is one frame's rows. Not every frame draws every row: GPUI
//! keeps a row it drew before while the row is unchanged and in the same
//! place, so a hover or an animated emoji draws its one row alone. All rows
//! draw again when the list moves (a scroll, a new message, another channel)
//! or the whole window is redrawn. So a run that only repeats rows on screen
//! changes nothing, unless a wheel just moved the list and most of them come
//! twice in a row, and a run with a row that was not on screen replaces them
//! when it is big enough, as does the biggest run just after a page scroll or
//! a whole redraw, once it holds more than half as many rows as were on screen
//! (or the window ends) and misses no row of the list timed between its own:
//! just after a scroll GPUI can draw only the rows the scroll brought in and
//! the cursor's. After a scroll of less than a page [`crate::nudge_rows`]
//! decides instead. A Discord id grows with time, so sorting the rows by id
//! puts them top to bottom.
//!
//! A mouse wheel draws only the rows it brings in, mostly one a frame, and
//! nothing tells of it beforehand. So a row that was not on screen has every
//! row drawn again, and a frame of few rows waits for that one: taken at once,
//! it left one row on screen after every wheel (task B193). A wheel that only
//! takes rows off brings none in: inside a message taller than the screen it
//! draws that one row, as a hover does. So every row is drawn again after a
//! wheel too (task B198), told of by the list's wheel handler on Linux
//! ([`crate::wheel`]) and by GPUI's input dispatcher on Windows and macOS
//! ([`crate::gpui_shortcuts`], task B203).
//!
//! Search results, pins and the inbox draw their messages with the same
//! render, beside the chat. Only a render called from the chat's own row
//! ([`crate::row_callers`]) counts as a row on screen and shows the cursor.

use std::{
   ops::Range,
   sync::{
      Mutex,
      OnceLock,
      PoisonError,
      atomic::{
         AtomicBool,
         Ordering,
      },
      mpsc,
   },
   time::{
      Duration,
      Instant,
   },
};

use crate::{
   draw_clock,
   gpui::{
      self,
      RawAnyElement,
   },
   nudge_rows::NudgeRows,
};

/// Row renders closer together than this belong to one frame. A frame draws
/// its rows within a millisecond or two, and frames come 16 ms apart at most
/// 60 per second. Under load the drawing thread can stop partway through a
/// frame: with 5 ms here its two halves were two frames, and half the rows
/// were taken for the rows on screen (task B101). Where the system counts
/// how long the thread waited for a processor, that is left out
/// ([`crate::draw_clock`], task B189a).
const FRAME_GAP: Duration = Duration::from_millis(10);

/// How long after a page scroll or a whole redraw the frames draw every row:
/// a forced redraw waits up to 100 ms for the one before it.
const WHOLE: Duration = Duration::from_millis(250);

/// How often at most a row that is not on screen has every row drawn again
/// while the rows on screen stay the same: once is enough unless the drawing
/// thread stops partway, and a row of another list never joins them.
const ASKS: usize = 3;

/// How long such a redraw counts among [`ASKS`].
const ASKED: Duration = Duration::from_secs(5);

/// How long after a wheel, and after the first redraw for it, every row is
/// drawn again: longer than [`WHOLE`], so a frame of few rows counts before the
/// next, and the last comes after the list's glide, which took 450 ms.
const WHEEL_LOOK: Duration = Duration::from_millis(300);

/// How many such redraws follow a wheel.
const WHEEL_LOOKS: u8 = 2;

/// The share of the cursor's color in the wash behind its row.
const WASH: f32 = 0.14;

/// The rows of the frame being drawn and the rows on screen.
#[derive(Debug, Default)]
struct Frames {
   drawing:    Vec<u64>,
   shown:      Vec<u64>,
   /// When the last row was drawn.
   at:         Option<Instant>,
   /// Until when each frame draws every row, after a page scroll or a whole
   /// redraw.
   whole:      Option<Instant>,
   /// The most rows a frame drew since [`Self::whole`] was set.
   whole_most: usize,
   /// How many rows were on screen when [`Self::whole`] was set: a frame in
   /// the window replaces them only when it draws more than half as many.
   whole_before: usize,
   /// The biggest frame in the window too small to replace the rows on
   /// screen yet: it does once the window ends with no bigger one.
   whole_pending: Option<Vec<u64>>,
   /// Every row a frame drew since [`Self::whole`] was set.
   whole_seen: Vec<u64>,
   /// Whether [`Self::whole`] was set by a scroll of less than a page, so
   /// [`Self::rows`] decides which rows are on screen.
   nudged: bool,
   rows: NudgeRows,
   /// The last frame that drew rows not on screen but too few to be all of
   /// them ([`Self::is_part`]), and when it first did.
   part: Option<(Vec<u64>, Instant)>,
   /// The last frame that drew only rows on screen, though not all of them.
   fewer: Vec<u64>,
   /// When a frame outside a window last brought rows in.
   brought: Option<Instant>,
   /// When the last wheel over the list, or the last redraw for it, was, and
   /// how many redraws are to come.
   wheel: Option<(Instant, u8)>,
   /// The rows every row was drawn again for since the rows on screen changed,
   /// and when.
   asked: Vec<(u64, Instant)>,
   /// Whether the frame being drawn had every row drawn again.
   asking: bool,
   /// Whether every row is to draw again ([`Self::take_ask`]).
   ask: bool,
   /// The function that renders the chat's own rows, where it was found.
   chat: Option<Range<usize>>,
}

impl Frames {
   const fn new() -> Self {
      Self {
         drawing:    Vec::new(),
         shown:      Vec::new(),
         at:         None,
         whole:      None,
         whole_most: 0,
         whole_before: 0,
         whole_pending: None,
         whole_seen: Vec::new(),
         nudged: false,
         rows: NudgeRows::new(),
         part: None,
         fewer: Vec::new(),
         brought: None,
         wheel: None,
         asked: Vec::new(),
         asking: false,
         ask: false,
         chat: None,
      }
   }

   /// Notes the row of message `id`, whose render has `callers`, when it is
   /// a row of the chat's own list. Whether it is: every row is where the
   /// chat's was not found.
   fn note_from(&mut self, id: u64, callers: &[usize], now: Instant) -> bool {
      let chat = self
         .chat
         .as_ref()
         .is_none_or(|chat| callers.iter().any(|caller| chat.contains(caller)));
      if chat {
         self.note(id, now);
      }
      chat
   }

   /// Notes that the row of message `id` rendered at `now`.
   fn note(&mut self, id: u64, now: Instant) {
      let gap = self
         .at
         .is_some_and(|at| now.saturating_duration_since(at) > FRAME_GAP);
      if gap || self.drawing.contains(&id) {
         self.finish();
      }
      self.drawing.push(id);
      self.at = Some(now);
      // After a nudge the next frames draw every row anyway.
      let nudging = self.nudged && self.whole.is_some_and(|until| now <= until);
      if nudging || self.shown.is_empty() || self.shown.contains(&id) {
         return;
      }
      self
         .asked
         .retain(|(_, then)| now.saturating_duration_since(*then) <= ASKED);
      if self.asked.iter().filter(|(asked, _)| *asked == id).count() < ASKS {
         self.asked.push((id, now));
         self.asking = true;
         self.ask = true;
      }
   }

   /// Whether every row is to draw again, told once: a row that was not on
   /// screen drew, and the list may have drawn no other.
   const fn take_ask(&mut self) -> bool {
      std::mem::replace(&mut self.ask, false)
   }

   /// Takes `rows` as the rows on screen.
   fn show(&mut self, rows: Vec<u64>) {
      if !rows.iter().any(|id| self.shown.contains(id)) {
         // Maybe another channel, whose rows are no part of this list.
         self.rows.forget_others(&rows);
      }
      self.shown = rows;
      self.part = None;
      self.fewer.clear();
      self.asked.clear();
   }

   /// Whether frame `rows`, which is not the rows on screen, drew only some of
   /// the list: no more than half as many as are on screen, or it misses one
   /// between its own.
   fn is_part(&self, rows: &[u64]) -> bool {
      let (Some(oldest), Some(newest)) = (rows.iter().min(), rows.iter().max()) else {
         return true;
      };
      let same_list = rows.iter().any(|id| self.shown.contains(id));
      let misses = self
         .shown
         .iter()
         .any(|id| (oldest..=newest).contains(&id) && !rows.contains(id));
      rows.len() * 2 <= self.shown.len()
         || (same_list && misses && rows.len() < self.shown.len())
   }

   /// Notes that every row draws again from `now`: the list scrolled or the
   /// whole window is being redrawn.
   fn moved(&mut self, now: Instant) {
      // The frame drawn before the move ends first, however recent, so its
      // rows count as the ones on screen: a scroll or a redraw is asked for
      // between frames, never while one draws.
      self.finish();
      self.settle(now);
      self.keep_pending();
      self.nudged = false;
      self.whole = Some(now + WHOLE);
      self.whole_most = 0;
      self.whole_before = self.shown.len();
      self.whole_pending = None;
      self.whole_seen.clear();
      self.part = None;
      self.asked.clear();
   }

   /// Notes a wheel over the list at `now`. Whether redraws for one before it
   /// were still to come.
   const fn wheeled(&mut self, now: Instant) -> bool {
      self.wheel.replace((now, WHEEL_LOOKS)).is_some()
   }

   /// Whether every row is to draw again at `now` for a wheel before it, which
   /// waits for a whole frame like a scroll. Not while such a wait is on.
   fn wheel_due(&mut self, now: Instant) -> bool {
      let Some((since, looks)) = self.wheel else {
         return false;
      };
      if now.saturating_duration_since(since) < WHEEL_LOOK
         || self.whole.is_some_and(|until| now <= until)
      {
         return false;
      }
      self.moved(now);
      self.wheel = (looks > 1).then_some((now, looks - 1));
      true
   }

   /// Notes that the list scrolled less than a page at `now`.
   fn nudged(&mut self, now: Instant) {
      let goes_on = self.nudged && self.whole.is_some_and(|until| now <= until);
      self.moved(now);
      if goes_on {
         self.rows.moved();
      } else {
         self.rows.start(&self.shown, now);
      }
      self.nudged = true;
   }

   /// Notes that the whole window is being redrawn at `now`, with the rows
   /// where they were (a cursor shown): it waits for a whole frame like a
   /// scroll, unless a scroll's wait is on. Restarting that wait dropped
   /// the frame it held, so with a held key showing the cursor on every
   /// repeat the rows on screen stayed the same while the list scrolled on
   /// (task B101). Nor does it end the frame being drawn then: the cursor is
   /// shown from another thread, and half a frame is not the rows on screen
   /// (task B126b).
   fn redrawn(&mut self, now: Instant) {
      if self.whole.is_some_and(|until| now <= until) {
         return;
      }
      self.finish();
      self.moved(now);
   }

   /// Takes the frame a wait cut short by another scroll held, the biggest
   /// it saw, as the rows on screen when it is part of the list on screen
   /// before: two rows or more, one of them on screen already. Under slow
   /// drawing a held key scrolls again before the wait ends, and a tall row
   /// makes a whole frame hold fewer than half the rows before it, so
   /// dropping it kept the rows on screen the same for good (task B101). A
   /// frame of only the rows the scroll brought in shares none of them, and
   /// a lone row drawn alone (a hover, an animation) is only one.
   fn keep_pending(&mut self) {
      if let Some(rows) = self.whole_pending.take()
         && rows.len() >= 2
         && rows.iter().any(|id| self.shown.contains(id))
      {
         self.show(rows);
      }
   }

   /// Whether frame `rows`, drawn just after a scroll or a whole redraw,
   /// misses a row of this list: one on screen before or drawn since, timed
   /// between its oldest and newest row. The list is one run of messages,
   /// so a frame of every row holds each of them; a frame that drew only
   /// some rows, the ones the scroll brought in and the cursor's, does not
   /// (task B72a). A frame that shares no row with them is another list (a
   /// channel switch) and misses none.
   fn has_gap(&self, rows: &[u64]) -> bool {
      let (Some(&oldest), Some(&newest)) = (rows.iter().min(), rows.iter().max()) else {
         return false;
      };
      let mut known = self.shown.iter().chain(&self.whole_seen);
      if !known.clone().any(|id| rows.contains(id)) {
         return false;
      }
      known.any(|id| (oldest..=newest).contains(id) && !rows.contains(id))
   }

   /// Takes the biggest frame of a window that ended at or before `now`
   /// without one big enough as the rows on screen: the list got shorter. So
   /// too a frame of few rows ([`Self::part`]) when no row on screen drew for
   /// as long, though every row was asked for: another, shorter list.
   fn settle(&mut self, now: Instant) {
      if self.whole.is_some_and(|until| now > until)
         && let Some(rows) = self.whole_pending.take()
      {
         self.show(rows);
      }
      if let Some((rows, _)) = self
         .part
         .take_if(|(_, since)| now.saturating_duration_since(*since) > WHOLE)
      {
         self.show(rows);
      }
   }

   /// Ends the frame being drawn and takes its rows as the rows on screen
   /// when they are all of them.
   fn finish(&mut self) {
      let rows = std::mem::take(&mut self.drawing);
      let asked = std::mem::take(&mut self.asking);
      let (Some(at), false) = (self.at, rows.is_empty()) else {
         return;
      };
      self.settle(at);
      // A move ends the frame before it, so what is drawn came after it.
      let whole = self.whole.is_some_and(|until| at <= until);
      if whole && self.nudged {
         self.rows.take(&mut self.shown, &rows, at);
         return;
      }
      if whole {
         self.rows.build(&rows, at);
         let gap = self.has_gap(&rows);
         for &id in &rows {
            if !self.whole_seen.contains(&id) {
               self.whole_seen.push(id);
            }
         }
         // A frame that misses a row between its own drew only some rows:
         // it is not the rows on screen (task B72a).
         if gap {
            return;
         }
         // Every row draws now: the biggest frame is the whole list, and
         // smaller ones a hover or an animation in it. A frame of only the
         // row a nudge scroll brought in can come before the whole list, so
         // a frame replaces the rows on screen only when it draws more than
         // half as many; a smaller one waits for the window to end, or for
         // the same frame again where it shares no row with them: the list
         // jumped to fewer, taller rows. Until the window ended, vimcord put
         // its cursor on a row from before the jump (task B189a1).
         //
         // A smaller one with a row not on screen counts too when it is big
         // enough: the list moved again, by a wheel.
         let big = rows.len() * 2 > self.whole_before;
         let new = rows.iter().any(|id| !self.shown.contains(id));
         if rows.len() >= self.whole_most || (new && big) {
            self.whole_most = rows.len();
            let jumped = rows.len() >= 2
               && self.whole_pending.as_ref() == Some(&rows)
               && !rows.iter().any(|id| self.shown.contains(id));
            if jumped || big {
               self.whole_pending = None;
               self.show(rows);
            } else {
               self.whole_pending = Some(rows);
            }
         }
         return;
      }
      if self.nudged {
         // The nudge's frames are over: its last one counts, and then this.
         self.rows.quiet(&mut self.shown, at);
         self.nudged = false;
      }
      // Only now: `quiet` looks how long ago the last row was built.
      self.rows.build(&rows, at);
      if rows.iter().all(|id| self.shown.contains(id)) {
         // A row on screen drew, so the list is still the one there: what
         // drew before was a row brought in and gone, or one measured.
         self.part = None;
         // Most of the rows, twice in a row just after some came in: the end
         // of a wheel took the others off screen and brought in none. At any
         // other time they are animations.
         let wheel = self
            .brought
            .is_some_and(|then| at.saturating_duration_since(then) <= WHOLE);
         if wheel
            && rows.len() < self.shown.len()
            && !self.is_part(&rows)
            && self.fewer == rows
         {
            self.show(rows);
         } else {
            self.fewer = rows;
         }
         return;
      }
      self.fewer.clear();
      if self.is_part(&rows) {
         let before = self.part.take().filter(|(part, _)| {
            part.len() == rows.len() && part.iter().all(|id| rows.contains(id))
         });
         // With no redraw to come, nothing would tell a row a wheel brought
         // in from another list.
         if before.is_none() && !asked {
            return;
         }
         // The same rows twice are all there are: a few tall ones. A lone
         // row may be drawn again by a hover or an animation in it.
         if before.is_none() || rows.len() < 2 {
            let since = before.map_or(at, |(_, since)| since);
            self.part = Some((rows, since));
            return;
         }
      }
      self.show(rows);
      self.brought = Some(at);
   }

   /// The rows on screen at `now`, oldest first.
   fn drawn(&mut self, now: Instant) -> Vec<u64> {
      if self
         .at
         .is_none_or(|at| now.saturating_duration_since(at) > FRAME_GAP)
      {
         self.finish();
      }
      self.settle(now);
      if self.nudged {
         self.rows.quiet(&mut self.shown, now);
      }
      let mut ids = self.shown.clone();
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
   let mut frames = FRAMES.lock().unwrap_or_else(PoisonError::into_inner);
   frames.note(id, draw_clock::step());
   let ask = frames.take_ask();
   drop(frames);
   if ask {
      crate::accessories::invalidate_discord_windows();
   }
}

/// Sets the function that renders the chat's own rows, for
/// [`note_from_render`].
pub fn chat_rows(chat: Range<usize>) {
   FRAMES.lock().unwrap_or_else(PoisonError::into_inner).chat = Some(chat);
}

/// [`note`] from inside the row's render. Whether the row may show the
/// cursor: a search result, a pin or an inbox message is not a row of the
/// chat, and does not.
pub fn note_from_render(id: u64) -> bool {
   if id == 0 || !wanted() {
      return false;
   }
   let mut frames = FRAMES.lock().unwrap_or_else(PoisonError::into_inner);
   let chat = frames.note_from(id, &crate::row_callers::callers(), draw_clock::step());
   let ask = frames.take_ask();
   drop(frames);
   if ask {
      crate::accessories::invalidate_discord_windows();
   }
   chat
}

/// Notes that the list scrolled, by less than a page for a `nudge`, so its
/// next frame draws every row: from the page scroll's detour.
pub fn list_moved(nudge: bool) {
   if wanted() {
      let mut frames = FRAMES.lock().unwrap_or_else(PoisonError::into_inner);
      // The key's scroll has every row drawn itself.
      frames.wheel = None;
      if nudge {
         frames.nudged(draw_clock::step());
      } else {
         frames.moved(draw_clock::step());
      }
   }
}

/// Notes a wheel over a message list, or on Windows and macOS anywhere in the
/// window, and has every row drawn again once the list moved
/// ([`Frames::wheel_due`]).
pub fn wheeled() {
   const STEP: Duration = Duration::from_millis(50);
   static WORKER: OnceLock<mpsc::Sender<()>> = OnceLock::new();
   if !wanted() {
      return;
   }
   let worker = WORKER.get_or_init(|| {
      let (tx, rx) = mpsc::channel::<()>();
      let _ = std::thread::Builder::new()
         .name("sunbird-wheel".to_owned())
         .spawn(move || {
            while rx.recv().is_ok() {
               loop {
                  std::thread::sleep(STEP);
                  let mut frames = FRAMES.lock().unwrap_or_else(PoisonError::into_inner);
                  let due = frames.wheel_due(draw_clock::look());
                  let over = frames.wheel.is_none();
                  drop(frames);
                  if due {
                     crate::accessories::invalidate_discord_windows();
                  }
                  if over {
                     break;
                  }
               }
            }
         });
      tx
   });
   let on = FRAMES
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .wheeled(draw_clock::look());
   if !on {
      let _ = worker.send(());
   }
}

/// Redraws the whole window, so its rows all draw again.
fn redraw() {
   FRAMES
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .moved(draw_clock::look());
   crate::accessories::invalidate_discord_windows();
}

/// The messages whose rows are on screen, oldest first.
pub fn drawn() -> Vec<u64> {
   if !WANTED.swap(true, Ordering::Relaxed) {
      // Rows only start being noted now: draw them so the next ask finds
      // them.
      redraw();
   }
   FRAMES
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .drawn(draw_clock::look())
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
   FRAMES
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .redrawn(draw_clock::look());
   crate::accessories::invalidate_discord_windows();
}

/// Takes the cursor down if mount `mount` is the one shown.
pub fn remove(mount: u64) {
   let mut cursor = CURSOR.lock().unwrap_or_else(PoisonError::into_inner);
   if cursor.is_some_and(|cursor| cursor.mount == mount) {
      *cursor = None;
      drop(cursor);
      redraw();
   }
}

/// Whether a chat row was drawn without `MessageRow::render`, by the row
/// helper through the chat list (Linux 2.0.100825). Such a row is never
/// wrapped by [`mark`], so the cursor is drawn there as the row's own
/// highlighted look instead ([`highlights`]).
static TABLE_DRAWN: AtomicBool = AtomicBool::new(false);

/// Notes that a chat row was drawn without the render, from the row helper's
/// detour.
pub fn table_drawn() {
   TABLE_DRAWN.store(true, Ordering::Relaxed);
}

/// Whether the cursor is drawn by the body builder's detour picking its
/// row's highlighted look (the bar and wash Discord gives a message it
/// jumps to), in the cursor's color: rows here are drawn without the render
/// [`mark`] wraps.
pub fn highlights() -> bool {
   TABLE_DRAWN.load(Ordering::Relaxed)
}

/// The highlighted look's background, hover background and bar, each
/// `0xRRGGBBAA`, when the cursor is on message `message`.
pub fn look_on(message: u64) -> Option<[u32; 3]> {
   if message == 0 {
      return None;
   }
   color_on(message).map(look)
}

/// The cursor's look in `argb`: the wash behind the row, a little stronger
/// under the pointer, and the bar in full.
fn look(argb: u32) -> [u32; 3] {
   let rgb = argb << 8;
   let alpha = |share: f32| {
      // A share of 0..=1 of the full alpha, so it fits a byte.
      #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "0..=255")]
      let byte = (share * 255.0).round() as u32;
      rgb | byte
   };
   [alpha(WASH), alpha(WASH * 1.5), rgb | 0xff]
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
   let _ = std::panic::catch_unwind(|| wrap(sret, argb, message));
}

/// Wraps the element in `sret` in a div with a 3 px bar of `argb` along its
/// left edge and a faint wash of it behind. The div notes where message
/// `message`'s row is drawn ([`crate::row_place`]).
fn wrap(sret: *mut RawAnyElement, argb: u32, message: u64) -> bool {
   if !gpui::supports_push_any() {
      return false;
   }
   let Some(mut outer) = gpui::v_stack(0.0) else {
      return false;
   };
   crate::row_place::track(&mut outer, message);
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

   /// `ms` milliseconds after `start`.
   fn at(start: Instant, ms: u64) -> Instant {
      start + Duration::from_millis(ms)
   }

   /// Draws `rows` as one frame at `ms`.
   fn frame(frames: &mut Frames, start: Instant, ms: u64, rows: &[u64]) {
      for &id in rows {
         frames.note(id, at(start, ms));
      }
   }

   #[test]
   fn the_first_frame_is_the_rows_on_screen_top_to_bottom() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[30, 10, 20]);
      assert_eq!(frames.drawn(at(start, 20)), vec![10, 20, 30]);
   }

   #[test]
   fn rows_of_a_second_list_are_not_on_screen() {
      const RENDER: usize = 0x500;
      const CHAT: usize = 0x1500;
      const RESULTS: usize = 0x9000;
      let start = Instant::now();
      let mut frames = Frames::new();
      frames.chat = Some(0x1000..0x2000);
      for id in [100, 200, 300] {
         assert!(frames.note_from(id, &[RENDER, CHAT], start));
      }
      // The search results beside the chat, 200 among them.
      for id in [50, 150, 200, 250] {
         assert!(!frames.note_from(id, &[RENDER, RESULTS], start));
      }
      assert_eq!(frames.drawn(at(start, 20)), vec![100, 200, 300]);
   }

   #[test]
   fn a_row_drawn_alone_leaves_the_rows_on_screen() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 30]);
      // An animated emoji in row 20, then a hover on row 30.
      frame(&mut frames, start, 400, &[20]);
      frame(&mut frames, start, 800, &[30]);
      frame(&mut frames, start, 820, &[20, 30]);
      assert_eq!(frames.drawn(at(start, 900)), vec![10, 20, 30]);
   }

   #[test]
   fn rows_that_were_not_on_screen_replace_them() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 30]);
      // Scrolled down by the mouse: 10 left, 40 came.
      frame(&mut frames, start, 400, &[20, 30, 40]);
      assert_eq!(frames.drawn(at(start, 500)), vec![20, 30, 40]);
      // Another channel.
      frame(&mut frames, start, 900, &[5, 6]);
      assert_eq!(frames.drawn(at(start, 1000)), vec![5, 6]);
   }

   #[test]
   fn a_channel_of_one_message_replaces_them_once_nothing_else_draws() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 30]);
      // Its lone row looks like one a wheel brought in: every row is drawn
      // again, and it alone is.
      frame(&mut frames, start, 900, &[7]);
      assert!(frames.take_ask());
      assert_eq!(frames.drawn(at(start, 920)), vec![10, 20, 30]);
      frame(&mut frames, start, 1000, &[7]);
      assert_eq!(frames.drawn(at(start, 1160)), vec![7]);
   }

   #[test]
   fn a_wheel_that_draws_a_row_a_frame_keeps_the_screen() {
      // Task B193: each frame of a wheel up drew the one row it brought in,
      // and that row alone was taken for the rows on screen.
      let start = Instant::now();
      let mut frames = Frames::new();
      let before: Vec<u64> = (20..=29).collect();
      frame(&mut frames, start, 0, &before);
      assert!(!frames.take_ask());
      for (ms, row) in [(400, 19), (416, 18), (440, 17), (480, 16)] {
         frame(&mut frames, start, ms, &[row]);
         assert!(frames.take_ask(), "row {row}: every row draws again");
         assert_eq!(frames.drawn(at(start, ms + 12)), before, "after row {row}");
      }
      // The frame asked for draws them all.
      let after: Vec<u64> = (16..=25).collect();
      frame(&mut frames, start, 580, &after);
      assert_eq!(frames.drawn(at(start, 600)), after);
      frames.take_ask();
      // The wheel's last frames take the bottom row off and bring in none.
      let end: Vec<u64> = (16..=24).collect();
      frame(&mut frames, start, 600, &end);
      frame(&mut frames, start, 616, &end);
      assert_eq!(frames.drawn(at(start, 630)), end);
      // Drawn again with nothing new, it asks for no more.
      frame(&mut frames, start, 640, &end);
      assert!(!frames.take_ask());
      assert_eq!(frames.drawn(at(start, 2000)), end);
   }

   #[test]
   fn a_wheels_new_row_beside_the_rows_under_the_pointer_keeps_the_screen() {
      let start = Instant::now();
      let mut frames = Frames::new();
      let before: Vec<u64> = (20..=29).collect();
      frame(&mut frames, start, 0, &before);
      // The hover goes from row 25 to 24 as the list moves under it.
      frame(&mut frames, start, 400, &[19, 24, 25]);
      assert_eq!(frames.drawn(at(start, 420)), before);
      // Only three tall rows fit now: drawn twice, they are all there are.
      frame(&mut frames, start, 500, &[18, 19, 20]);
      assert_eq!(frames.drawn(at(start, 520)), before);
      frame(&mut frames, start, 530, &[20, 19, 18]);
      assert_eq!(frames.drawn(at(start, 550)), vec![18, 19, 20]);
   }

   #[test]
   fn a_wheel_to_and_fro_never_leaves_one_row() {
      let start = Instant::now();
      let mut frames = Frames::new();
      let screen: Vec<u64> = (20..=29).collect();
      frame(&mut frames, start, 0, &screen);
      // Row 19 comes in and is gone again before every row draws.
      for ms in (400..2400).step_by(400) {
         frame(&mut frames, start, ms, &[19]);
         frame(&mut frames, start, ms + 100, &screen);
      }
      frame(&mut frames, start, 2400, &[19]);
      assert_eq!(frames.drawn(at(start, 2900)), screen);
      // Some time later it has every row drawn again as before.
      frames.take_ask();
      frame(&mut frames, start, 9000, &[19]);
      assert!(frames.take_ask());
   }

   #[test]
   fn a_wheel_inside_a_tall_message_leaves_it_alone_on_screen() {
      // From a trace of a wheel up in a message taller than the screen: only
      // that row drew, and the four below stayed on screen (task B198).
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[14, 15, 16, 17, 18]);
      frames.wheeled(at(start, 400));
      frame(&mut frames, start, 420, &[14]);
      frame(&mut frames, start, 600, &[14]);
      assert!(!frames.wheel_due(at(start, 650)), "the list still glides");
      assert!(frames.wheel_due(at(start, 700)));
      frame(&mut frames, start, 720, &[14]);
      assert_eq!(frames.drawn(at(start, 960)), vec![14]);
   }

   #[test]
   fn a_wheels_last_frame_drawn_once_is_the_rows_on_screen() {
      // From the same trace: the glide's end took row 13 off, in one frame.
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[9, 10, 11, 12, 13]);
      frames.wheeled(at(start, 400));
      assert!(frames.wheel_due(at(start, 700)));
      frame(&mut frames, start, 720, &[9, 10, 11, 12, 13]);
      frame(&mut frames, start, 890, &[9, 10, 11, 12]);
      assert_eq!(frames.drawn(at(start, 910)), vec![9, 10, 11, 12, 13]);
      assert!(frames.wheel_due(at(start, 1000)));
      frame(&mut frames, start, 1020, &[9, 10, 11, 12]);
      assert_eq!(frames.drawn(at(start, 1040)), vec![9, 10, 11, 12]);
      assert!(!frames.wheel_due(at(start, 9000)), "two redraws a wheel");
   }

   #[test]
   fn a_wheel_that_moves_nothing_leaves_the_rows_on_screen() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 30]);
      frames.wheeled(at(start, 400));
      assert!(frames.wheel_due(at(start, 700)));
      // An animated row before the whole frame.
      frame(&mut frames, start, 710, &[20]);
      frame(&mut frames, start, 730, &[10, 20, 30]);
      assert_eq!(frames.drawn(at(start, 990)), vec![10, 20, 30]);
   }

   #[test]
   fn animated_rows_drawn_twice_leave_the_others_on_screen() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 30]);
      for ms in [400, 440, 480] {
         frame(&mut frames, start, ms, &[20, 30]);
      }
      assert_eq!(frames.drawn(at(start, 600)), vec![10, 20, 30]);
   }

   #[test]
   fn a_wheel_just_after_a_cursor_is_shown_counts() {
      let start = Instant::now();
      let mut frames = Frames::new();
      let before: Vec<u64> = (20..=29).collect();
      frame(&mut frames, start, 0, &before);
      frames.redrawn(at(start, 400));
      frame(&mut frames, start, 410, &before);
      frame(&mut frames, start, 430, &[19]);
      assert!(frames.take_ask());
      // A tall row came in: fewer rows than the redraw's own frame.
      let after: Vec<u64> = (19..=26).collect();
      frame(&mut frames, start, 530, &after);
      assert_eq!(frames.drawn(at(start, 550)), after);
   }

   #[test]
   fn a_row_that_never_joins_the_screen_is_asked_for_a_few_times() {
      let start = Instant::now();
      let mut frames = Frames::new();
      let mut asks = 0;
      for ms in (0..2000).step_by(100) {
         frame(&mut frames, start, ms, &[10, 20, 30, 40]);
         // The pins beside the chat, where they cannot be told apart.
         frame(&mut frames, start, ms + 20, &[20, 5]);
         asks += usize::from(frames.take_ask());
      }
      assert_eq!(asks, ASKS);
      assert_eq!(frames.drawn(at(start, 2100)), vec![10, 20, 30, 40]);
   }

   #[test]
   fn after_a_scroll_the_biggest_frame_is_the_rows_on_screen() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 30, 40]);
      // Scrolled so 10 left and nothing came, with an animated row drawn
      // alone just before and just after the whole list.
      frames.moved(at(start, 400));
      frame(&mut frames, start, 410, &[30]);
      frame(&mut frames, start, 430, &[20, 30, 40]);
      frame(&mut frames, start, 450, &[30]);
      assert_eq!(frames.drawn(at(start, 500)), vec![20, 30, 40]);
      // Past the window a lone row changes nothing again.
      frame(&mut frames, start, 900, &[40]);
      assert_eq!(frames.drawn(at(start, 1000)), vec![20, 30, 40]);
   }

   #[test]
   fn a_one_row_frame_after_a_nudge_scroll_keeps_the_rows_on_screen() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 30, 40, 50]);
      // Nudged down a row: the frame that draws only the row scrolled in
      // comes before the one that draws the whole list.
      frames.moved(at(start, 400));
      frame(&mut frames, start, 405, &[60]);
      assert_eq!(frames.drawn(at(start, 420)), vec![10, 20, 30, 40, 50]);
      frame(&mut frames, start, 430, &[20, 30, 40, 50, 60]);
      assert_eq!(frames.drawn(at(start, 450)), vec![20, 30, 40, 50, 60]);
   }

   #[test]
   fn a_scroll_right_after_a_frame_counts_its_rows() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 30, 40, 50]);
      // The scroll comes a millisecond after the last row was drawn.
      frames.moved(at(start, 1));
      frame(&mut frames, start, 17, &[60]);
      assert_eq!(frames.drawn(at(start, 40)), vec![10, 20, 30, 40, 50]);
   }

   #[test]
   fn a_frame_with_a_gap_after_a_scroll_keeps_the_rows_on_screen() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[300, 310, 320, 330]);
      // k's nudge up: a frame of two rows the scroll brought in, then one of
      // the cursor's row and two more brought in, without the two between
      // (task B72a). The frame is not the rows on screen: the row above the
      // cursor's there is two messages up.
      frames.moved(at(start, 400));
      frame(&mut frames, start, 405, &[250, 280]);
      frame(&mut frames, start, 421, &[100, 200, 300]);
      assert_eq!(frames.drawn(at(start, 430)), vec![300, 310, 320, 330]);
      // The whole list then, fewer rows than before: a tall row came in.
      frame(&mut frames, start, 437, &[200, 250, 280, 300]);
      assert_eq!(frames.drawn(at(start, 450)), vec![200, 250, 280, 300]);
   }

   #[test]
   fn scrolls_in_a_row_keep_the_frame_the_one_before_drew() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 30, 40, 50, 60]);
      // A held k nudges up every 60 ms under slow drawing, and a tall link
      // preview fills the list: each nudge draws two rows, fewer than half
      // the six before, and the next nudge comes before the window ends
      // (task B101). The rows the last nudge drew are the rows on screen.
      frames.moved(at(start, 400));
      frame(&mut frames, start, 440, &[8, 10]);
      frames.moved(at(start, 460));
      assert_eq!(frames.drawn(at(start, 470)), vec![8, 10]);
      frame(&mut frames, start, 500, &[7, 8]);
      frames.moved(at(start, 520));
      frame(&mut frames, start, 560, &[6, 7]);
      assert_eq!(frames.drawn(at(start, 580)), vec![6, 7]);
   }

   #[test]
   fn a_frame_the_drawing_thread_paused_in_is_one_frame() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 30, 40, 50, 60, 70, 80, 90]);
      // A scroll, then its whole frame drawn in two halves 8 ms apart under
      // load (task B101): the first half is not the rows on screen.
      frames.moved(at(start, 400));
      frame(&mut frames, start, 420, &[5, 10, 20, 30, 40]);
      frame(&mut frames, start, 428, &[50, 60, 70, 80]);
      assert_eq!(frames.drawn(at(start, 450)), vec![5, 10, 20, 30, 40, 50, 60, 70, 80]);
   }

   #[test]
   fn a_cursor_shown_during_a_scroll_keeps_its_wait() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 30, 40, 50, 60]);
      // A nudge, its whole frame of two tall rows, then the cursor shown
      // again on the next repeat: the wait goes on with the frame it holds,
      // which is the rows on screen once it ends (task B101).
      frames.moved(at(start, 400));
      frame(&mut frames, start, 440, &[8, 10]);
      frames.redrawn(at(start, 450));
      frame(&mut frames, start, 470, &[8, 10]);
      assert_eq!(frames.drawn(at(start, 660)), vec![8, 10]);
   }

   #[test]
   fn a_cursor_shown_with_no_scroll_waits_for_a_whole_frame() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 30, 40]);
      // The list got shorter while no wait was on: the whole frame after
      // the cursor is shown is the rows on screen.
      frames.redrawn(at(start, 400));
      frame(&mut frames, start, 410, &[20, 30]);
      assert_eq!(frames.drawn(at(start, 700)), vec![20, 30]);
   }

   #[test]
   fn a_scroll_before_the_whole_list_drew_keeps_the_rows_on_screen() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 30, 40, 50]);
      // Only the row the nudge brought in drew before the next nudge: it
      // is not the rows on screen.
      frames.moved(at(start, 400));
      frame(&mut frames, start, 405, &[60]);
      frames.moved(at(start, 460));
      assert_eq!(frames.drawn(at(start, 470)), vec![10, 20, 30, 40, 50]);
   }

   #[test]
   fn a_frame_of_another_channel_in_a_redraw_window_is_the_rows_on_screen() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[100, 300, 500]);
      // Another channel's rows, whose times fall between the old ones.
      frames.moved(at(start, 400));
      frame(&mut frames, start, 410, &[200, 400, 600]);
      assert_eq!(frames.drawn(at(start, 430)), vec![200, 400, 600]);
   }

   #[test]
   fn a_small_frame_is_the_rows_on_screen_once_the_redraw_window_ends() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 30, 40]);
      // A redraw that finds a list of one row: no bigger frame comes.
      frames.moved(at(start, 400));
      frame(&mut frames, start, 410, &[7]);
      assert_eq!(frames.drawn(at(start, 500)), vec![10, 20, 30, 40]);
      assert_eq!(frames.drawn(at(start, 700)), vec![7]);
   }

   #[test]
   fn a_frame_still_drawing_is_not_taken_yet() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20]);
      frame(&mut frames, start, 400, &[20, 30]);
      let now = at(start, 400) + Duration::from_micros(500);
      assert_eq!(frames.drawn(now), vec![10, 20]);
      assert_eq!(frames.drawn(at(start, 420)), vec![20, 30]);
   }

   #[test]
   fn a_row_drawn_twice_starts_the_next_frame() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 10, 30]);
      // The second frame, 10 and 30, has a new row beside a kept one.
      assert_eq!(frames.drawn(at(start, 20)), vec![10, 30]);
   }

   #[test]
   fn a_cursor_shown_halfway_through_a_frame_does_not_cut_it() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 30, 40, 50, 60]);
      frames.moved(at(start, 400));
      // vimcord shows the cursor while the list builds the frame's rows.
      frame(&mut frames, start, 410, &[20, 30, 40, 50]);
      frames.redrawn(at(start, 410));
      frame(&mut frames, start, 411, &[60, 70]);
      assert_eq!(frames.drawn(at(start, 430)), vec![20, 30, 40, 50, 60, 70]);
   }

   #[test]
   fn after_a_nudge_rows_built_far_off_are_not_the_rows_on_screen() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[26, 27, 28]);
      frames.nudged(at(start, 400));
      // Rows built once to be measured, with none of those on screen.
      frame(&mut frames, start, 416, &[5, 6, 7, 8]);
      assert_eq!(frames.drawn(at(start, 430)), vec![26, 27, 28]);
      frame(&mut frames, start, 432, &[25, 26, 27]);
      frame(&mut frames, start, 448, &[25, 26, 27]);
      assert_eq!(frames.drawn(at(start, 470)), vec![25, 26, 27]);
   }

   #[test]
   fn a_nudges_last_frame_never_comes_back_over_another_channel() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 30]);
      frames.nudged(at(start, 400));
      frame(&mut frames, start, 416, &[20, 30, 40]);
      // Row 10 left; 40 waits for a second frame.
      assert_eq!(frames.drawn(at(start, 430)), vec![20, 30]);
      // Another channel, long after the nudge.
      frame(&mut frames, start, 5000, &[100, 200, 300]);
      frame(&mut frames, start, 5016, &[100, 200, 300]);
      assert_eq!(frames.drawn(at(start, 6000)), vec![100, 200, 300]);
   }

   #[test]
   fn a_nudges_last_frame_counts_when_the_next_row_draws_long_after() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[10, 20, 30]);
      frames.nudged(at(start, 400));
      frame(&mut frames, start, 416, &[20, 30, 40]);
      // Nobody asked before a hover drew row 30.
      frame(&mut frames, start, 5000, &[30]);
      assert_eq!(frames.drawn(at(start, 5020)), vec![20, 30, 40]);
   }

   #[test]
   fn rows_drawn_before_a_held_row_are_not_left_out() {
      // From a trace of a held k with 16 busy loops: 31 to 35 and 29, 30 drew
      // before the scroll that holds the cursor's row, and 25 to 28 after the
      // nudge behind it. The rows between were forgotten, and the cursor went
      // from 36 to 28 (task B190).
      let start = Instant::now();
      let mut frames = Frames::new();
      let before: Vec<u64> = (36..=45).collect();
      frame(&mut frames, start, 0, &before);
      frames.nudged(at(start, 400));
      frame(&mut frames, start, 401, &[31, 32, 33, 34, 35]);
      frames.nudged(at(start, 404));
      frame(&mut frames, start, 405, &[29, 30]);
      frames.moved(at(start, 406));
      frames.nudged(at(start, 407));
      frame(&mut frames, start, 408, &[28, 27, 26, 25]);
      assert_eq!(frames.drawn(at(start, 423)), (25..=45).collect::<Vec<_>>());
   }

   #[test]
   fn rows_of_a_frame_a_scroll_cut_are_not_left_out() {
      // From another such trace: the scroll came after 14 to 16 of a frame of
      // nine drew, and 17 to 22 alone were the rows on screen.
      let start = Instant::now();
      let mut frames = Frames::new();
      let before: Vec<u64> = (14..=22).collect();
      frame(&mut frames, start, 0, &before);
      frame(&mut frames, start, 400, &[14, 15, 16]);
      frames.moved(at(start, 442));
      frame(&mut frames, start, 443, &[17, 18, 19, 20, 21, 22]);
      frames.nudged(at(start, 446));
      frame(&mut frames, start, 447, &[13]);
      frame(&mut frames, start, 449, &[13, 12, 11, 10, 9]);
      assert_eq!(frames.drawn(at(start, 600)), (9..=22).collect::<Vec<_>>());
   }

   #[test]
   fn rows_of_the_channel_before_do_not_join_after_a_nudge() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frame(&mut frames, start, 0, &[105, 205, 305, 405]);
      frame(&mut frames, start, 400, &[300, 400, 500, 600]);
      frames.nudged(at(start, 600));
      frame(&mut frames, start, 610, &[200, 100]);
      frame(&mut frames, start, 626, &[100, 200, 300, 400, 500, 600]);
      assert_eq!(frames.drawn(at(start, 640)), vec![100, 200, 300, 400, 500, 600]);
   }

   #[test]
   fn the_look_washes_the_row_and_draws_the_bar_in_full() {
      // vimcord's blue: a 14% wash (36 of 255), 21% under the pointer.
      assert_eq!(look(0xFF_61_AF_EF), [0x61_AF_EF_24, 0x61_AF_EF_36, 0x61_AF_EF_FF]);
   }

   #[test]
   fn nothing_drawn_is_no_rows() {
      assert_eq!(Frames::new().drawn(Instant::now()), Vec::<u64>::new());
   }

   #[test]
   fn a_jump_to_fewer_rows_is_the_rows_on_screen_once_drawn_twice() {
      // From a trace of G in a channel opened where it was left: ten rows
      // on screen, then five tall ones at its end, and the cursor went on
      // one of the ten (task B189a1).
      let start = Instant::now();
      let mut frames = Frames::new();
      let before: Vec<u64> = (33..=42).collect();
      frame(&mut frames, start, 0, &before);
      frames.moved(at(start, 20));
      frame(&mut frames, start, 28, &[51, 50, 49, 48, 47]);
      frame(&mut frames, start, 41, &[47, 48, 49, 50, 51]);
      assert_eq!(frames.drawn(at(start, 52)), before, "rows built once may be measured only");
      frame(&mut frames, start, 57, &[47, 48, 49, 50, 51]);
      assert_eq!(frames.drawn(at(start, 68)), vec![47, 48, 49, 50, 51]);
   }
}
