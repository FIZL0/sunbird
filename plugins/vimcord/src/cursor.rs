//! The message cursor: a highlight on one message on screen, which j and k
//! move one message at a time, as in ~/repos/vimcord. It moves over the rows
//! the message list drew last (`drawn-messages`), oldest first. When it
//! reaches the top or bottom row, which may be cut off, the list scrolls a
//! nudge so the row shows whole. gg and G scroll to an end and take the first
//! or last row, and the scroll keys keep it on a row that shows. H, M and L
//! put it on the top, middle or bottom row, L on the one before a last row
//! that the message box may hide; zt, zz and zb scroll its row to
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
      EDGE_MS,
      HELD_MS,
      SCROLLED_MS,
      After,
      Along,
      AtEdge,
      EDGE_REACH,
      Landed,
      Landing,
      OnTheWay,
      Rows,
      after_scroll,
      at_edge,
      at_edge_does,
      bottom_row,
      end_row,
      ends_at_oldest,
      landing,
      margin,
      nearest_inside,
      needs_more,
      newest_goes_on,
      next_look,
      pace,
      reach,
      scrolls_after,
      still_due,
      stitch,
      top_row,
      view,
      way_back,
   },
   fresh_rows::{
      Fresh,
      Seen,
   },
   held_clock::HeldClock,
   hold_speed::Hold,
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
         now,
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
         UiError,
         align_message,
         current_place,
         drawn_message,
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

/// How many rows of the average height on screen a nudge scrolls at
/// least: a page's rows, as Page Down's step, are taken as the rows on
/// screen.
const NUDGE_ROWS: f64 = 1.5;

/// The most a nudge scrolls, in Page Down's steps, however fast a held key
/// goes: less than the page, so the cursor's row near the edge stays on
/// screen (task B94).
const MOST_NUDGE_PAGES: f64 = 0.5;

/// The most a nudge and the nudge ahead of it scroll together, in Page
/// Down's steps, from a cursor on the edge row (task B101a).
const MOST_AHEAD_PAGES: f64 = EDGE_REACH;

/// Pages that reach the top or bottom of any list.
const END_PAGES: f64 = 1e6;

/// The deferred tag of the wait for the list to draw after a scroll.
pub const SETTLE_TAG: u32 = 300;

/// How long the list takes to draw after a nudge or a scroll: a few frames.
/// A j or k's wait ends sooner, as soon as the list draws (task B72).
const SETTLE_MS: u32 = 60;

/// How often a j or k's wait looks whether the list has drawn: about half
/// a frame.
const POLL_MS: u32 = 8;

/// How long a j or k's wait gives a nudge before it scrolls another, when
/// the list drew and still shows no row past the cursor: a frame and a half,
/// so the draw is the nudge's own.
const MORE_MS: u32 = 24;

/// The same when the rows on screen did not change at all, as inside a row
/// taller than the nudge: two frames and a half.
const STILL_MS: u32 = 40;

/// How long after a nudge the next one ahead of the cursor waits: the rows
/// on screen tell where it took the cursor only two frames later. One nudge
/// a repeat, each measured from before the last, scrolled the cursor off
/// screen (task B126b).
const NUDGE_MS: u64 = 40;

/// How long after a nudge a held key's wait on the edge row leaves the list
/// alone: on a busy machine a nudge takes 90 to 120 ms to draw. Holding the
/// row before that ([`hold_row`]) counted from where it was before the nudge
/// and scrolled the list back up to a page (task B189a).
const DRAWS_MS: u64 = 150;

/// How long after a held key's last press the cursor's row is looked for: the
/// key was let go, and the last nudge drew. On a busy machine repeats of a key
/// still down come up to 370 ms apart, and with 120 ms here the list scrolled
/// back in the middle of a hold (task B189).
const LET_GO_MS: u32 = 400;

/// How long the list takes to draw after a scroll back, before the next look.
const BACK_MS: u32 = 120;

/// How far, in Page Down's steps, and how often at most the list scrolls
/// back to it, or looks whether it is on screen. The row is within a nudge of
/// the edge, which counting rows cannot rule out where their heights differ.
/// One look was too few: on a busy machine the last nudges had not drawn yet,
/// and took the row off screen after it (task B189a). The first look only
/// has every row drawn again ([`bring_back`]).
const BACK_PAGES: f64 = 0.3;
const BACK_TRIES: u8 = 4;

/// The first look after gg and G: the list jumps to an end, and gg's end may
/// load older messages. Later looks wait [`SCROLLED_MS`] for other rows.
const END_SETTLE_MS: u32 = 150;

/// How often at most gg scrolls a page on. Few, and no more than a page each,
/// as it would else go on through the older messages that Discord loads at the
/// top.
const END_TRIES: u8 = 2;

/// How long gg and a scroll key look for the rows their scrolls bring. On a
/// busy machine each took longer to draw than [`SCROLLED_MS`], and the cursor
/// stayed on a row from before it (tasks B365 and B505).
const JUMP_MS: u64 = 5000;

/// How long `H`, `M` and `L`, which mostly scroll nothing, look for the rows
/// that their cursor's own redraw shows: half a second on a busy machine. No
/// longer, as the cursor goes along with a wheel meanwhile (task B505).
const SCREEN_MS: u64 = 1000;

/// How long after a single j or k other rows are looked for: after a mouse
/// wheel on a busy machine the ones on screen were told of up to 2.2 s later
/// (task B567a).
const LANDED_MS: u32 = 3000;

/// How long G at most goes on through the newer messages that Discord loads at
/// the bottom: far enough for a long scroll up, and an end where new messages
/// never stop coming (task B398).
const NEWEST_MS: u64 = 20_000;

/// How long a wait gives a channel that just opened to draw its rows before
/// it gives up (task B182): one opened for the first time asks Discord's
/// servers for its messages first (task B183).
const FIRST_DRAW_MS: u32 = 5000;

/// Where the cursor goes once the list has drawn after a scroll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Then {
   /// Rows on from a row, for j and k (see [`crate::cursor_steps`]).
   Along(Rows),
   /// The newest row on screen, or the oldest, after G and gg in `channel`.
   /// One scroll can stop a few rows short, so each look scrolls on as `on`
   /// says (task B200). `last` is the rows on screen ([`view`]) at the last
   /// look and the message it put the cursor on, none before the first.
   End { on: On, channel: Option<u64>, last: Option<(u64, u64)> },
   /// Stays, or comes to the nearest row that shows when scrolled off.
   Stay,
   /// As `Stay`, after a scroll key, `H`, `M` or `L`: it also leaves a last
   /// row that the message box may hide, and a first row that may be cut off
   /// ([`after_scroll`]). `view` is the rows on screen
   /// ([`view`]) before they draw. `from` is the cursor's message before the
   /// scroll, which each look counts from until one finds no other rows, as
   /// the first may see only some of the new rows. `at` is where the last look
   /// left it: once another key moved it, this wait leaves it alone. It looks
   /// on until `until`, and then for as long as other rows come
   /// ([`next_look`]).
   Scrolled { view: u64, from: Option<u64>, at: Option<u64>, until: u64 },
   /// Stays, unless the rows on screen turn out to be others than the j or k
   /// landed on ([`Landed`]), looked for until `until`.
   Landed { landed: Landed, until: u64 },
   /// The row `H`, `M` or `L` takes, pressed before `channel`, which just
   /// opened, drew its rows ([`to_screen_row`]).
   Screen { spot: Spot, channel: Option<u64> },
   /// Message `id`, once on screen; else up another page, `tries` more
   /// times (`gd`).
   Find { id: u64, tries: u8 },
   /// Stays, and the list scrolls back to it when a held key's last nudge
   /// took its row off screen, `tries` more times (task B126b).
   Back { tries: u8 },
}

/// How gg and G scroll on after a look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum On {
   /// gg: a page, `tries` more times, while other rows come, and none once a
   /// look found the same ones: later rows may be a wheel's, so only the
   /// cursor goes along, until `until`. The rows on screen when it was
   /// pressed, `before` ([`view`]), use up no try: the list has not drawn
   /// yet, or was at its top, which look the same.
   Oldest { tries: u8, before: u64, until: u64 },
   /// G: to the end again, until [`newest_goes_on`] says it is there or it is
   /// `until`. After a long scroll up Discord no longer holds the newest
   /// messages, and loads some more each time the list is at its end (task
   /// B398). `idle` is how many looks in a row found no other rows.
   Newest { idle: u8, until: u64 },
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
   /// The rows on screen ([`view`]) when j or k last asked for a nudge:
   /// while they stay the same, the nudge has not drawn yet.
   static NUDGED: Cell<Option<u64>> = const { Cell::new(None) };
   /// When the last nudge was asked, for [`nudging`].
   static NUDGED_AT: Cell<u64> = const { Cell::new(0) };
   /// The pages the last nudge scrolled, down when above zero.
   static NUDGE: Cell<f64> = const { Cell::new(0.0) };
   /// A held key's scrolls not seen drawn yet ([`nudge_by`]).
   static ON_THE_WAY: Cell<OnTheWay> = const { Cell::new(OnTheWay::new()) };
   /// [`NUDGED`] when a nudge ahead of it was asked: one per nudge.
   static AHEAD: Cell<Option<u64>> = const { Cell::new(None) };
   /// The row [`hold_row`] last held, whether for a j, and when.
   static HELD: Cell<Option<(u64, bool, u64)>> = const { Cell::new(None) };
   /// Whether the host ever told where a row is ([`hold_row`]).
   static PLACED: Cell<bool> = const { Cell::new(false) };
   /// The edge row when a held key last scrolled a nudge, whether for a j,
   /// and when ([`nudge_list`]).
   static EDGE: Cell<Option<(u64, bool, u64)>> = const { Cell::new(None) };
   /// The time those are told by ([`ran`]).
   static CLOCK: Cell<HeldClock> = const { Cell::new(HeldClock::new()) };
   /// The presses of j and k so far, for a held key's speed (task B94).
   static HOLD: Cell<Hold> = const { Cell::new(Hold::new()) };
   /// The rows on screen when the cursor's row was last among them.
   static BEFORE: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
   /// Messages the last j or k moves: more than one once a held key sped
   /// up, and its nudges scroll that much further.
   static SPEED: Cell<usize> = const { Cell::new(1) };
   /// The channel the rows on screen were last seen in ([`rows`]).
   static SEEN: RefCell<Seen> = const { RefCell::new(Seen::new()) };
   /// The newest message seen on screen in that channel: below an older last
   /// row the list goes on (task B196).
   static NEWEST: Cell<Option<u64>> = const { Cell::new(None) };
   /// The oldest message seen there: above a newer first row the list goes on
   /// (task B197).
   static OLDEST: Cell<Option<u64>> = const { Cell::new(None) };
}

/// Asks for the rows on screen once, so the host notes them from now on and
/// the first j finds them.
pub fn start() {
   let _ = drawn_messages();
}

/// The rows on screen, oldest first; None while another channel opened and
/// the list still shows the last one's (task B182). Once it drew, the
/// cursor's message there and a j or k's wait from it are dropped: the next
/// j or k starts on the newest row.
fn rows() -> Option<Vec<u64>> {
   let drawn = drawn_messages();
   let home = |id| drawn_message(id)?.channel();
   let fresh = SEEN.with_borrow_mut(|seen| seen.look(current_place().channel, &drawn, now(), home));
   match fresh {
      Fresh::Same => {},
      Fresh::Stale => return None,
      Fresh::New => {
         NEWEST.set(None);
         OLDEST.set(None);
         if AT.get().is_some_and(|at| !drawn.contains(&at)) {
            AT.set(None);
            SHOWN.set(None);
         }
         if let Some((Then::Along(wait), _)) = THEN.get()
            && wait.from.is_some_and(|from| !drawn.contains(&from))
         {
            cancel_settle();
         }
      },
   }
   NEWEST.set(NEWEST.get().max(drawn.last().copied()));
   OLDEST.set(OLDEST.get().into_iter().chain(drawn.first().copied()).min());
   Some(drawn)
}

/// The rows on screen for a j (`down`) or k: for a held key, with the
/// cursor's row put back when a nudge took it just off screen ([`stitch`]).
/// A tap may follow `u` or `d`, which page it off for good. None as for
/// [`rows`].
fn rows_for(down: bool) -> Option<Vec<u64>> {
   let drawn = rows()?;
   let at = AT.get();
   if at.is_some_and(|at| drawn.contains(&at)) {
      BEFORE.with_borrow_mut(|before| before.clone_from(&drawn));
      return Some(drawn);
   }
   if !HOLD.get().repeating() {
      return Some(drawn);
   }
   Some(BEFORE.with_borrow(|before| stitch(drawn, before, at, down)))
}

/// Looks for a held key's cursor once no press came for [`LET_GO_MS`], unless a
/// wait is on: the next press starts it again.
fn look_back() {
   if HOLD.get().repeating() && !matches!(THEN.get(), Some((Then::Along(_), _))) {
      settle(Then::Back { tries: BACK_TRIES }, LET_GO_MS);
   }
}

/// Scrolls the list back to the cursor's row when it is off screen.
///
/// The last scroll of a held key can draw only the rows it brought in. The
/// host then still tells of rows that left the screen, the cursor's among
/// them, or the cursor's row is on screen without its bar. So the first look
/// shows the cursor again, which draws every row (task B189a1).
fn bring_back(tries: u8) {
   if tries == BACK_TRIES
      && let Some(at) = AT.get()
   {
      put(at);
   }
   let Some(drawn) = rows() else {
      return;
   };
   let Some(down) = way_back(&drawn, AT.get()) else {
      if tries > 0 {
         settle(Then::Back { tries: tries - 1 }, BACK_MS);
      }
      return;
   };
   if tries > 0
      && crate::press::mode() != Mode::Insert
      && nudge_by(&drawn, if down { BACK_PAGES } else { -BACK_PAGES })
   {
      settle(Then::Back { tries: tries - 1 }, BACK_MS);
   }
}

/// Moves the cursor or scrolls for `step`'s cursor move, asked by a press or
/// a key `repeat`.
pub fn go(step: Move, repeat: bool) {
   // This key counts, not an `H`, `M` or `L` still waiting for rows.
   if matches!(THEN.get(), Some((Then::Screen { .. }, _))) {
      cancel_settle();
   }
   // A row held for k may be anywhere once another key moved or scrolled, and
   // one held for j too.
   for noted in [&HELD, &EDGE] {
      let goes_on = noted.get().is_some_and(|(_, down, _)| match step {
         Move::Down => down,
         Move::Up => !down,
         _ => false,
      });
      if !goes_on {
         noted.set(None);
      }
   }
   match step {
      Move::Down => {
         along(true, repeat);
         look_back();
      },
      Move::Up => {
         along(false, repeat);
         look_back();
      },
      Move::Newest => to_end(true),
      Move::Oldest => to_end(false),
      Move::Scroll { amount, down } => {
         let pages = if down { amount.pages() } else { -amount.pages() };
         // Notes the newest and the oldest message before they scroll away
         // ([`NEWEST`], [`OLDEST`]).
         let drawn = rows();
         // In a channel that has not drawn yet the cursor is still the last
         // one's, and goes once it draws: the wait took that for another key's
         // move, and put none (task B198).
         let at = drawn.as_ref().and_then(|_| AT.get());
         let before = view(&drawn.unwrap_or_default());
         if scroll(pages) {
            let until = now() + JUMP_MS;
            settle(Then::Scrolled { view: before, from: at, at, until }, SCROLLED_MS);
         } else {
            page(down, 1);
         }
      },
      Move::Screen(spot) => to_screen_row(spot),
      Move::Align(spot) => align(spot),
   }
}

/// `H`, `M`, `L`: the cursor to the top, middle or bottom row on screen,
/// without scrolling. Only an `L` on the newest message seen so far scrolls a
/// nudge down, as j does there: more may lie below it, with its row behind the
/// message box, and at the channel's end the nudge moves nothing (task B196).
/// An `H` on the oldest one seen scrolls up likewise, as its row may be cut off.
/// In a channel that just opened it waits for the rows, as j does (task B199).
/// After a wheel the rows can still be those from before it on a busy machine.
/// Showing the cursor draws them all again, so it looks on as after a scroll
/// key (task B505).
fn to_screen_row(spot: Spot) {
   let Some(drawn) = rows() else {
      settle(Then::Screen { spot, channel: current_place().channel }, 0);
      return;
   };
   if drawn.is_empty() || REFUSED.get() {
      return;
   }
   let (id, edge) = match spot {
      Spot::Top => (top_row(&drawn, OLDEST.get()), drawn.first()),
      Spot::Middle => (Some(drawn[screen_row(drawn.len(), spot)]), None),
      Spot::Bottom => (bottom_row(&drawn, NEWEST.get()), drawn.last()),
   };
   let Some(id) = id else {
      return;
   };
   // Also where two rows are drawn and more lie past them ([`bottom_row`]), but
   // not where one is: it fills the screen, and shows (task B198).
   if !put(id) {
      return;
   }
   if drawn.len() > 1 && edge == Some(&id) {
      nudge_list(&drawn, spot == Spot::Bottom);
   }
   let (view, at, until) = (view(&drawn), Some(id), now() + SCREEN_MS);
   settle(Then::Scrolled { view, from: at, at, until }, SCROLLED_MS);
}

/// `zt`, `zz`, `zb`: scrolls the cursor's message to the top, middle or
/// bottom of the screen, from where Phoenix drew its row
/// (`align-message`), else by an estimate from its place among the rows on
/// screen ([`align_pages`]). The cursor stays on it. With no cursor on
/// screen it does nothing, as there is no message to scroll.
fn align(spot: Spot) {
   let drawn = rows().unwrap_or_default();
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
   rows()?.contains(&id).then_some(id)
}

/// Puts the cursor on message `id`: at once when its row is on screen,
/// else after scrolling up a page at a time, at most [`FIND_PAGES`] times,
/// and a toast says so when it is not found then.
pub fn go_to(id: u64) {
   if rows().is_some_and(|drawn| drawn.contains(&id)) {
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

/// One message down or up, as [`crate::cursor_steps::along`] says, or more
/// once a held key sped up ([`crate::hold_speed`]): the move goes that many
/// rows on, as far as the rows on screen reach, and a wait takes that many.
fn along(down: bool, repeat: bool) {
   let mut hold = HOLD.get();
   // Before the press counts: the delay before the first repeat, and the time
   // before a tap, are no stall.
   tick(repeat && hold.repeating());
   let speed = hold.press(now(), down, repeat);
   HOLD.set(hold);
   SPEED.set(speed);
   // Without a cursor drawn, j and k page as before.
   if REFUSED.get() {
      page(down, 1);
      return;
   }
   let sign = if down { 1 } else { -1 };
   let by = i32::try_from(speed).unwrap_or(1);
   let scaled = |rows: Rows| Rows { rows: rows.rows.signum() * by, ..rows };
   // A wait that lands first ([`Along::Land`]) leaves at most a new wait
   // on the rows just looked at, which the next look counts on; a frame
   // that drew only some rows may make it look again once more.
   for _ in 0..4 {
      let pending = match THEN.get() {
         Some((Then::Along(rows), _)) => Some(rows),
         _ => None,
      };
      // The channel that just opened has not drawn: the cursor waits for
      // its rows and goes on the newest (task B182). Presses meanwhile go
      // no further, as during a nudge.
      let Some(drawn) = rows_for(down) else {
         settle(Then::Along(Rows::new(None, sign, &[])), SETTLE_MS);
         return;
      };
      let age = ran().saturating_sub(NUDGED_AT.get());
      if NUDGED.get().is_some_and(|seen| seen != view(&drawn))
         || !still_due(NUDGE.get(), age, down)
      {
         NUDGED.set(None);
      }
      match crate::cursor_steps::along(&drawn, AT.get(), pending, NUDGED.get(), down) {
         Along::Page => page(down, 1),
         Along::Put { id, nudge } => {
            let (id, nudge) = further(&drawn, id, nudge, down, speed);
            let nudge = nudge && !nudging();
            let from = AT.get();
            if !moved(down, &drawn, id) {
               page(down, 1);
               return;
            }
            if nudge {
               nudge_list(&drawn, down);
            }
            look_on(&drawn, from, down, true);
         },
         // Where the list cannot scroll by a share of a page, it pages.
         Along::Wait(rows) => {
            if hold_row(&drawn, down, 0) || nudge_list(&drawn, down) {
               settle(Then::Along(scaled(rows)), SETTLE_MS);
            } else {
               page(down, 1);
            }
         },
         // A held key's cursor was on screen a repeat ago: its row is
         // missing from a frame that drew only some rows, not paged off by
         // `u` or `d`, so the wait never takes a row the other way (task
         // B105).
         Along::Recheck(rows) => {
            if hold.repeating() {
               nudge_ahead(&drawn, down);
            }
            let rows = Rows { seen: rows.seen || hold.repeating(), ..rows };
            look_again(&drawn, scaled(rows));
         },
         // The settle under way takes the row too, when it wakes: at most
         // the held key's speed either way, so nothing queues, or what a late
         // repeat it began with counts for ([`crate::hold_speed`]).
         Along::Count(rows) => {
            let rows = pending.map_or(rows, |wait| {
               // A key the other way takes back the whole late repeat.
               let most = if wait.rows.signum() == sign { by.max(wait.rows.abs()) } else { by };
               Rows { rows: (wait.rows + sign * by).clamp(-most, most), ..rows }
            });
            if let Some((_, ms)) = THEN.get() {
               THEN.set(Some((Then::Along(rows), ms)));
            }
         },
         Along::Land(wait) => {
            cancel_settle();
            land(&drawn, wait);
            continue;
         },
      }
      return;
   }
}

/// Scrolls the list a nudge down or up for j or k, with `drawn` on screen,
/// and notes it so the next nudge waits for this one to draw. False when the
/// host cannot.
///
/// After a scroll alone GPUI draws again only the rows it brought in, and
/// the host can take those few for the rows on screen for a while (task
/// B69). Showing the cursor again redraws every row, so the next frame
/// holds them all.
///
/// A held key's nudge that brought no new edge row yet is not followed by
/// another for [`EDGE_MS`]: where Discord still loads messages they added up, and took the
/// cursor's row off screen (task B111).
fn nudge_list(drawn: &[u64], down: bool) -> bool {
   fills_the_reach(drawn, down) || held_back(drawn, down) || nudge_by(drawn, nudge_pages(down, drawn.len()))
}

/// Whether a held key's last nudge from the edge row of the rows `drawn` holds
/// back the next ([`nudge_list`]); notes the next where it does not.
fn held_back(drawn: &[u64], down: bool) -> bool {
   let edge = if down { drawn.last() } else { drawn.first() };
   if let Some(&edge) = edge
      && HOLD.get().repeating()
   {
      if recent(EDGE.get(), edge, down, EDGE_MS) {
         return true;
      }
      EDGE.set(Some((edge, down, ran())));
   }
   false
}

/// Whether `noted` is row `row` for a j (`down`) or k, less than `within`
/// milliseconds ago.
fn recent(noted: Option<(u64, bool, u64)>, row: u64, down: bool, within: u64) -> bool {
   noted.is_some_and(|(noted, way, when)| {
      noted == row && way == down && ran().saturating_sub(when) < within
   })
}

/// The time by [`HeldClock`], which every press and look of a held key moves
/// on, so one that comes after a long stall finds the last scroll still new.
fn ran() -> u64 {
   tick(HOLD.get().repeating())
}

/// Moves [`ran`]'s clock on, with a key `held` since its last step or not.
fn tick(held: bool) -> u64 {
   let mut clock = CLOCK.get();
   let at = clock.step(now(), held);
   CLOCK.set(clock);
   at
}

/// Whether the last nudge is too recent for the rows on screen to show it.
fn nudging() -> bool {
   ran().saturating_sub(NUDGED_AT.get()) < NUDGE_MS
}

/// Scrolls the list `pages` as a nudge with `drawn` on screen
/// ([`nudge_list`]), or less so that the cursor's row stays on it
/// ([`reach`]), but a fifth of a page at least. For a held key what is still
/// on its way counts too, and where that leaves less than a fifth nothing
/// scrolls: the list is about to.
fn nudge_by(drawn: &[u64], pages: f64) -> bool {
   let down = pages > 0.0;
   if fills_the_reach(drawn, down) {
      return true;
   }
   let most = reach(drawn, AT.get(), down).max(NUDGE_PAGES) - due(drawn, down);
   let pages = pages.clamp(-most, most);
   if !scroll(pages) {
      return false;
   }
   on_the_way(drawn, pages);
   NUDGED.set(Some(view(drawn)));
   NUDGED_AT.set(ran());
   NUDGE.set(pages);
   if let Some(at) = AT.get() {
      put(at);
   }
   true
}

/// Whether a held key's scrolls on their way leave less than a fifth of a
/// page for the next.
fn fills_the_reach(drawn: &[u64], down: bool) -> bool {
   let due = due(drawn, down);
   due > 0.0 && reach(drawn, AT.get(), down) - due < NUDGE_PAGES
}

/// The pages a held key's scrolls down, or up, have still to draw.
fn due(drawn: &[u64], down: bool) -> f64 {
   if HOLD.get().repeating() {
      ON_THE_WAY.get().due(drawn, down, ran(), DRAWS_MS)
   } else {
      0.0
   }
}

/// Notes a scroll of `pages` asked with `drawn` on screen, for [`due`].
fn on_the_way(drawn: &[u64], pages: f64) {
   ON_THE_WAY.set(ON_THE_WAY.get().and(pages, drawn, ran(), DRAWS_MS));
}

/// Whether a held key's last nudge may still be on its way to the screen.
fn drawing() -> bool {
   HOLD.get().repeating() && ran().saturating_sub(NUDGED_AT.get()) < DRAWS_MS
}

/// Holds the cursor's row on screen, half a page from the edge a j (`down`)
/// or k goes to, where a wait there calls for it ([`at_edge_does`]). A row
/// the cursor only just came to is not drawn with it yet, so the host cannot
/// tell where it is: the wait goes on, with no scroll, for two looks, or as
/// long as it takes where the host has told before. False when a nudge is
/// due instead.
fn hold_row(drawn: &[u64], down: bool, stalls: u8) -> bool {
   let Some(at) = AT.get() else {
      return false;
   };
   if drawing() {
      return true;
   }
   let held = recent(HELD.get(), at, down, HELD_MS);
   match at_edge_does(stalls, HOLD.get().repeating(), held) {
      AtEdge::Nudge => return false,
      AtEdge::Rest => return true,
      AtEdge::Hold => {},
   }
   let (edge, pages) = if down {
      (ListSpot::Bottom, MOST_NUDGE_PAGES)
   } else {
      (ListSpot::Top, -MOST_NUDGE_PAGES)
   };
   match align_message(at, edge) {
      Ok(()) => PLACED.set(true),
      Err(UiError::Failed) if stalls <= 1 || PLACED.get() => return true,
      Err(_) => return false,
   }
   if !scroll(pages) {
      return false;
   }
   HELD.set(Some((at, down, ran())));
   // From where the row is now, whatever was on its way.
   ON_THE_WAY.set(OnTheWay::new());
   on_the_way(drawn, pages);
   NUDGED.set(Some(view(drawn)));
   NUDGED_AT.set(ran());
   // No nudge ahead of it ([`nudge_ahead`]): the row is as far as it goes.
   NUDGE.set(MOST_AHEAD_PAGES.copysign(pages));
   // Every row draws again, as after a nudge ([`nudge_list`]).
   put(at);
   true
}

/// For a held j (`down`) or k whose cursor waits on the edge row of the
/// rows `drawn` while the last nudge draws (task B101a): the list scrolls
/// once more the same way, so the rows the next repeats take are on their
/// way, up to [`MOST_AHEAD_PAGES`] with the nudge, and no more than it.
/// Once per nudge: the cursor goes on once the list drew.
fn nudge_ahead(drawn: &[u64], down: bool) {
   let nudged = NUDGED.get();
   if AHEAD.get() == nudged || !crate::cursor_steps::waits_on_edge(drawn, AT.get(), nudged, down) {
      return;
   }
   let nudge = NUDGE.get();
   if (nudge > 0.0) != down {
      return;
   }
   let most = MOST_AHEAD_PAGES.min(reach(drawn, AT.get(), down));
   let pages = (most - nudge.abs().max(due(drawn, down))).min(nudge.abs());
   let pages = if down { pages } else { -pages };
   if pages.abs() > 0.0 && (pages > 0.0) == down && scroll(pages) {
      on_the_way(drawn, pages);
      AHEAD.set(nudged);
   }
}

/// A nudge's pages down, or up, with `rows` rows on screen: a fifth of a
/// page, or more where the rows are tall, so a nudge brings in more than one
/// row and a held key does not outrun the list (task B72); times the held
/// key's speed, up to [`MOST_NUDGE_PAGES`] (task B94).
fn nudge_pages(down: bool, rows: usize) -> f64 {
   #[expect(clippy::cast_precision_loss, reason = "a few dozen rows")]
   let pages = NUDGE_PAGES.max(NUDGE_ROWS / rows.max(1) as f64);
   #[expect(clippy::cast_precision_loss, reason = "a speed of a few messages")]
   let pages = (pages * SPEED.get() as f64).min(MOST_NUDGE_PAGES.max(pages));
   // A held key goes on: a fifth of a page was less than one tall row, and
   // [`nudge_by`] keeps the cursor's row on screen (task B126b).
   let pages = if HOLD.get().repeating() { pages.max(MOST_NUDGE_PAGES) } else { pages };
   if down { pages } else { -pages }
}

/// Where a held key's move that `speed` messages a press goes, from the
/// row past the cursor, `id`, which [`crate::cursor_steps::along`] picked:
/// `speed - 1` rows further, or fewer near the edge of the rows `drawn` on
/// screen ([`pace`]), and whether the list scrolls a nudge ahead of it, as it
/// does once the row comes within [`margin`] of the edge.
fn further(drawn: &[u64], id: u64, nudge: bool, down: bool, speed: usize) -> (u64, bool) {
   let Some(next) = drawn.iter().position(|&row| row == id) else {
      return (id, nudge);
   };
   if speed <= 1 {
      return (id, nudge);
   }
   let last = drawn.len() - 1;
   let past = if down { last - next } else { next } + 1;
   let more = pace(past, speed) - 1;
   let to = if down { next + more } else { next - more };
   let margin = margin(drawn.len(), speed);
   let near_edge = if down { last - to <= margin } else { to <= margin };
   (drawn[to], nudge || (near_edge && NUDGED.get().is_none()))
}

/// Puts the cursor on message `id` for a j (`down`) or k, and logs it for
/// vimcord-check's walk, with how many messages it moved over the rows
/// `drawn` when more than one ("by 3"). False when the host refuses to draw
/// it.
fn moved(down: bool, drawn: &[u64], id: u64) -> bool {
   let key = if down { "j" } else { "k" };
   let at = |row: Option<u64>| row.and_then(|row| drawn.iter().position(|&drawn| drawn == row));
   let by = match (at(AT.get()), at(Some(id))) {
      (Some(from), Some(to)) => from.abs_diff(to),
      _ => 1,
   };
   if by > 1 {
      write(Level::Info, &format!("message cursor: {key} on {id} by {by}"));
   } else {
      write(Level::Info, &format!("message cursor: {key} on {id}"));
   }
   put(id)
}

/// To the newest or the oldest message.
fn to_end(down: bool) {
   // Notes the newest message before it scrolls away ([`NEWEST`]).
   rows();
   let before = view(&drawn_messages());
   if scroll(if down { END_PAGES } else { -END_PAGES }) {
      let on = if down {
         On::Newest { idle: 0, until: now() + NEWEST_MS }
      } else {
         On::Oldest { tries: END_TRIES, before, until: now() + JUMP_MS }
      };
      settle(Then::End { on, channel: current_place().channel, last: None }, END_SETTLE_MS);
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

/// Drops the wait under way: its deferred side wakes and does nothing.
fn cancel_settle() {
   THEN.set(None);
   SETTLES.set(SETTLES.get().wrapping_add(1));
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
   // A j or k's wait, a scroll key's, and gg's and G's after their first
   // look, end as soon as the list draws, the rest after `ms`;
   // either waits on, up to [`FIRST_DRAW_MS`], for a channel that just
   // opened to draw (task B182).
   let mut waited = 0;
   loop {
      let polls = matches!(
         THEN.get(),
         Some((Then::Along(_) | Then::Landed { .. } | Then::Scrolled { .. } | Then::End { last: Some(_), .. }, _))
      );
      let left = ms.saturating_sub(waited);
      let nap = if left == 0 {
         POLL_MS
      } else if polls {
         POLL_MS.min(left)
      } else {
         left
      };
      sleep(nap).await;
      waited += nap;
      ran();
      // A later key's settle came meanwhile and does the move instead.
      if SETTLES.get() != number {
         return;
      }
      let drew = match THEN.get() {
         Some((Then::Along(wait), _)) => rows_for(wait.rows >= 0).map(|drawn| {
            crate::cursor_steps::drew(&drawn, wait)
               || (waited >= MORE_MS && needs_more(&drawn, wait))
               || (waited >= STILL_MS && at_edge(&drawn, wait))
         }),
         Some((
            Then::Scrolled { view: before, .. }
            | Then::Landed { landed: Landed { view: before, .. }, .. }
            | Then::End { last: Some((before, _)), .. },
            _,
         )) => rows().map(|drawn| view(&drawn) != before),
         _ => rows().map(|_| false),
      };
      match drew {
         Some(drew) if drew || waited >= ms => break,
         None if waited >= FIRST_DRAW_MS => {
            cancel_settle();
            return;
         },
         _ => {},
      }
   }
   let Some((then, _)) = THEN.take() else {
      return;
   };
   if let Then::Along(wait) = then {
      if let Some(drawn) = rows_for(wait.rows >= 0) {
         land(&drawn, wait);
         // A j and a k that took each other back moved nothing.
         if wait.rows != 0 {
            look_on(&drawn, wait.from, wait.rows > 0, wait.seen);
         }
      }
      look_back();
      return;
   }
   if let Then::Landed { landed, until } = then {
      landed_look(landed, until);
      return;
   }
   if let Then::Back { tries } = then {
      bring_back(tries);
      return;
   }
   if let Then::Screen { spot, channel } = then {
      // Not in a channel opened after the press, nor once typing began.
      if channel == current_place().channel && crate::press::mode() != Mode::Insert {
         to_screen_row(spot);
      }
      return;
   }
   let Some(drawn) = rows().filter(|drawn| !drawn.is_empty()) else {
      return;
   };
   let here = AT.get().and_then(|id| drawn.iter().position(|&row| row == id));
   let id = match (then, here) {
      // Another channel opened, or another key moved the cursor.
      (Then::End { channel, .. }, _) if channel != current_place().channel => return,
      (Then::End { last: Some((_, at)), .. }, _) if AT.get() != Some(at) => return,
      (Then::End { on, channel, last }, _) => {
         let down = matches!(on, On::Newest { .. });
         let Some(end) = end_row(&drawn, last.map(|(_, at)| at), down) else {
            // A slow frame can miss the first rows: gg looks on (task B365).
            if let (On::Oldest { until, .. }, Some((_, at))) = (on, last)
               && now() < until
            {
               settle(Then::End { on, channel, last: Some((view(&drawn), at)) }, SCROLLED_MS);
            }
            return;
         };
         // The channel's end, also where a message past it was deleted. G
         // knows its own only once it stops.
         if !down {
            OLDEST.set(Some(end));
         }
         end
      },
      (Then::Scrolled { at, .. }, _) if at != AT.get() => return,
      (Then::Scrolled { view: before, from, until, .. }, _) => {
         let id = after_scroll(&drawn, from, OLDEST.get(), NEWEST.get());
         // Also on the same row: Discord may have drawn only the rows that the
         // scroll brought in, which leaves the ones before it in `drawn`, the
         // cursor's among them. Showing it draws every row (task B505).
         put(id);
         let shown = view(&drawn);
         let same = shown == before;
         // A new cursor on the last row: as for `L` ([`to_screen_row`]).
         if same && from.is_none() && drawn.len() > 1 && drawn.last() == Some(&id) {
            nudge_list(&drawn, true);
         }
         if let Some(ms) = next_look(!same, ms, now() < until) {
            let from = if same { Some(id) } else { from };
            settle(Then::Scrolled { view: shown, from, at: Some(id), until }, ms);
         }
         return;
      },
      (Then::Along(_) | Then::Back { .. } | Then::Landed { .. } | Then::Screen { .. }, _) => return,
      (Then::Stay, Some(here)) => drawn[here],
      (Then::Stay, None) => nearest_inside(&drawn, AT.get()),
      (Then::Find { id, .. }, _) if drawn.contains(&id) => id,
      (Then::Find { id, tries }, _) => {
         find_further(id, tries);
         return;
      },
   };
   if Some(id) != AT.get() || SHOWN.with_borrow(Option::is_none) {
      put(id);
   }
   if let Then::End { on, channel, last } = then {
      let shown = view(&drawn);
      let changed = last.is_none_or(|(before, _)| before != shown);
      // Page Up and Page Down are the message box's own in INSERT.
      let normal = crate::press::mode() != Mode::Insert;
      let again = |on| settle(Then::End { on, channel, last: Some((shown, id)) }, SCROLLED_MS);
      match on {
         On::Oldest { until, .. } if now() >= until => {},
         On::Oldest { before, .. } if shown == before => again(on),
         On::Oldest { tries, before, until } => {
            let on = changed && tries > 0 && normal && scroll(-1.0);
            again(On::Oldest { tries: if on { tries - 1 } else { 0 }, before, until });
         },
         On::Newest { idle, until } => {
            let idle = if changed { 0 } else { idle + 1 };
            if !newest_goes_on(id, NEWEST.get(), idle) {
               NEWEST.set(Some(id));
            } else if normal && now() < until && scroll(END_PAGES) {
               again(On::Newest { idle, until });
            }
         },
      }
   }
}

/// Ends a j or k's wait on the rows `drawn` now: the cursor lands, and what
/// is left scrolls a nudge and waits again, or looks again
/// ([`crate::cursor_steps::landing`]).
fn land(drawn: &[u64], wait: Rows) {
   let down = wait.rows >= 0;
   let landing = landing(drawn, wait);
   // For vimcord-check's held k: no more of its repeats can move the cursor
   // until Discord loads older messages (task B111).
   if landing.is_some_and(|landing| ends_at_oldest(drawn, wait, landing)) {
      write(Level::Info, "message cursor: k waits at the oldest loaded message");
   }
   match landing {
      None => {},
      Some(Landing::Put(id)) => {
         if Some(id) != AT.get() || SHOWN.with_borrow(Option::is_none) {
            moved(down, drawn, id);
         }
         // Its row by the edge may be cut off: the list scrolls after it,
         // unless a nudge for these rows is on its way (task B112), or the
         // wait gave up on a row it holds ([`hold_row`]).
         if wait.rows != 0
            && !recent(HELD.get(), id, down, HELD_MS)
            && scrolls_after(drawn, id, down, nudging())
            && NUDGED.get() != Some(view(drawn))
         {
            nudge_list(drawn, down);
         }
      },
      // A held key's wait of several rows that moved some of them ends
      // there, on the edge row, and the list scrolls a nudge after it:
      // the rest would move the cursor again, maybe after the key is let
      // go (task B94). A wait of one row moves nothing here.
      Some(Landing::Further(id, _)) if Some(id) != wait.from => {
         moved(down, drawn, id);
         nudge_list(drawn, down);
      },
      Some(Landing::Further(id, rest)) => {
         if Some(id) != AT.get() {
            moved(down, drawn, id);
         }
         // A look while the nudge still draws is none at the list's end.
         let rest = if drawing() { Rows { stalls: wait.stalls, ..rest } } else { rest };
         // A nudge that brought no row past the cursor met messages not
         // loaded yet, or a tall row: there the next goes as far as one may
         // (task B126b).
         let scrolled = if hold_row(drawn, down, rest.stalls) {
            true
         } else if rest.stalls > 0 {
            // A held key's add up while Discord draws nothing: two in 50 ms
            // took the row off screen (task B189).
            fills_the_reach(drawn, down)
               || held_back(drawn, down)
               || nudge_by(drawn, MOST_NUDGE_PAGES.copysign(f64::from(rest.rows)))
         } else {
            nudge_list(drawn, rest.rows > 0)
         };
         if scrolled {
            settle(Then::Along(rest), SETTLE_MS);
         }
      },
      Some(Landing::Recheck(again)) => look_again(drawn, again),
      Some(Landing::Back { down, again }) => {
         // The nudge that took it off screen drew: the next is a new one.
         NUDGED.set(None);
         ON_THE_WAY.set(OnTheWay::new());
         if crate::press::mode() != Mode::Insert {
            scroll(if down { BACK_PAGES } else { -BACK_PAGES });
         }
         look_again(drawn, again);
      },
   }
}

/// Looks on after a single j (`down`) or k from `from`, on screen (`seen`) or
/// not, landed on the rows `drawn`: they may be from before a mouse wheel
/// ([`Landed`]).
fn look_on(drawn: &[u64], from: Option<u64>, down: bool, seen: bool) {
   let waits = matches!(
      THEN.get(),
      Some((
         Then::Along(_) | Then::Back { .. } | Then::Find { .. } | Then::End { last: None, .. },
         _,
      ))
   );
   if from.is_none() || waits || HOLD.get().repeating() {
      return;
   }
   if let Some(at) = AT.get() {
      let landed = Landed { from, at, down, seen, view: view(drawn), drew: false };
      settle(Then::Landed { landed, until: now() + u64::from(LANDED_MS) }, LANDED_MS);
   }
}

/// One look after a j or k that `landed`, unless another key moved the cursor
/// meanwhile or typing began.
fn landed_look(landed: Landed, until: u64) {
   if AT.get() != Some(landed.at) || crate::press::mode() == Mode::Insert {
      return;
   }
   let Some(drawn) = rows().filter(|drawn| !drawn.is_empty()) else {
      return;
   };
   match landed.look(&drawn, OLDEST.get(), NEWEST.get(), now() < until) {
      After::Look(landed) => {
         // Draws every row, as after a scroll key.
         put(landed.at);
         settle(Then::Landed { landed, until }, SCROLLED_MS);
      },
      After::Stay => {},
      After::Again(rows) => land(&drawn, rows),
      After::Nudge => {
         nudge_list(&drawn, landed.down);
      },
   }
}

/// Waits for the list to draw again and then takes `rows`. When the
/// cursor's row is not among the rows `drawn`, the host may hold a frame
/// that drew only some rows for a long while (GPUI keeps the others drawn):
/// showing the cursor again redraws every row, so the next look finds them
/// all (task B69).
fn look_again(drawn: &[u64], rows: Rows) {
   if let Some(at) = AT.get()
      && !drawn.contains(&at)
   {
      put(at);
   }
   settle(Then::Along(rows), SETTLE_MS);
}
