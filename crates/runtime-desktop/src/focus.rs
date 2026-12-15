//! Puts Phoenix's keyboard focus in a list, for `ui.focus-list`
//! ([`phoenix_sigs::locate::focus`]).
//!
//! A call queues the list and presses F6, Phoenix's next jump section. The
//! detour on the jump finds the list's section among the window's, runs one
//! of Phoenix's own jumps toward it and presses F6 again, until the section
//! holds the focus: it lands on the list's own focus stop and rings a row
//! (the open channel, a server) without opening it. When the window's
//! keyboard navigation is off there are no sections: the detour turns it on
//! and presses F6 once more. The call waits for the detour's outcome. Linux
//! only, like the locator and the key it sends.

use std::{
   sync::{
      Condvar,
      Mutex,
      OnceLock,
      PoisonError,
      atomic::{
         AtomicU64,
         Ordering,
      },
   },
   time::{
      Duration,
      Instant,
   },
};

use phoenix_hook::image::Image;
use phoenix_runtime::{
   FocusList,
   UiRefusal,
};
use phoenix_sigs::locate::focus;

/// `(forward: bool, &mut Window, &mut App) -> bool`.
type JumpFn = unsafe extern "C" fn(bool, usize, usize) -> bool;
/// `(out: &mut Sections, &Window, &App)`.
type SectionsFn = unsafe extern "C" fn(*mut Sections, usize, usize);
/// `(&Section, &Window, &App) -> bool`.
type HoldsFn = unsafe extern "C" fn(*const u8, usize, usize) -> bool;
/// `(&mut Sections)`.
type DropFn = unsafe extern "C" fn(*mut Sections);
/// `(on: bool, &mut Window, &mut App)`, keyboard navigation on or off.
type KeyboardFn = unsafe extern "C" fn(bool, usize, usize);

/// F6's evdev code, Phoenix's next jump section.
const F6: u32 = 64;

/// How long after an F6 that found no sections the next is pressed: a few
/// frames, so Discord has had one with keyboard navigation on.
const KEYBOARD_AFTER: Duration = Duration::from_millis(150);

/// How long after a jump the next F6 is pressed: a few frames, so the focus
/// the jump gave is in place before the next asks which section holds it.
const JUMP_AFTER: Duration = Duration::from_millis(50);

/// More jumps than any window has sections: a list the focus has not reached
/// by then is given up on.
const MOST_JUMPS: u8 = 8;

/// The size of one section in the vector the jump gathers.
const SECTION: usize = 0x38;

/// A list whose F6 has not reached the jump by now never will, so it is
/// dropped rather than steering a later F6 the user presses.
const STALE: Duration = Duration::from_secs(1);

/// How long a call waits to hear whether the focus reached its list: past
/// [`KEYBOARD_AFTER`] and [`MOST_JUMPS`] jumps [`JUMP_AFTER`] apart.
const WAIT: Duration = Duration::from_millis(1500);

/// The jump's `Vec<Section>` as it lays it out: capacity, pointer, length.
#[repr(C)]
struct Sections {
   cap: usize,
   ptr: *mut u8,
   len: usize,
}

struct Found {
   jump:     JumpFn,
   sections: SectionsFn,
   holds:    HoldsFn,
   drop:     DropFn,
   keyboard: KeyboardFn,
}

static FOUND: OnceLock<Found> = OnceLock::new();

/// A list waiting for its next F6 to reach the jump.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Queued {
   /// Which call it is, so it hears its own outcome.
   call:     u64,
   list:     FocusList,
   /// When this F6 was pressed.
   at:       Instant,
   /// Whether an F6 for it found no sections and turned keyboard navigation
   /// on.
   keyboard: bool,
   /// The jumps made for it so far, one per F6.
   jumps:    u8,
}

static QUEUED: Mutex<Option<Queued>> = Mutex::new(None);

/// How long after this module's last F6 one reaching the jump is still taken
/// for one of its own: past the 2.5 to 5 s Discord's main thread stalls at a
/// load of 100 and up on 16 cores (task B121).
const OURS_FOR: Duration = Duration::from_secs(10);

/// The F6s this module pressed that have not reached the jump yet. Under load
/// one can reach it after its call gave up waiting: Phoenix's own jump would
/// then move the focus a section on, onto the account panel at times, where
/// a Return opens the account's popout, which then takes every F6. A user's
/// F6 that comes while one of these is in flight is taken for it: rare, and
/// it then does what a late one of these would.
#[derive(Clone, Debug, PartialEq, Eq)]
struct InFlight {
   /// When each was pressed, oldest first.
   pressed: Vec<Instant>,
}

impl InFlight {
   const fn new() -> Self {
      Self { pressed: Vec::new() }
   }

   /// Notes an F6 about to be pressed at `now`, before it is sent, so one
   /// that reaches the jump at once is already known.
   fn pressed(&mut self, now: Instant) {
      self.pressed.push(now);
   }

   /// Takes back the last F6 noted, which could not be sent.
   fn unsent(&mut self) {
      self.pressed.pop();
   }

   /// Whether the F6 reaching the jump at `now` is one of this module's: one
   /// pressed within [`OURS_FOR`] is in flight. Each older one is forgotten,
   /// so an F6 that never came takes the user's own only within
   /// [`OURS_FOR`] of this module's last press.
   fn arrived(&mut self, now: Instant) -> bool {
      self
         .pressed
         .retain(|&at| now.saturating_duration_since(at) <= OURS_FOR);
      if self.pressed.is_empty() {
         return false;
      }
      self.pressed.remove(0);
      true
   }
}

static IN_FLIGHT: Mutex<InFlight> = Mutex::new(InFlight::new());

/// What the jump did for a call: put the focus in its list, or found no
/// such list on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
   Focused,
   NotShown,
}

static CALLS: AtomicU64 = AtomicU64::new(0);
static OUTCOME: Mutex<Option<(u64, Outcome)>> = Mutex::new(None);
static SETTLED: Condvar = Condvar::new();

/// Hooks the jump, from [`crate::prepare`], before Discord's threads run.
pub fn install(image: &Image<'static>, ix: &crate::located::LazyIndex<'_>) {
   let found = match crate::located::get("focus::focus_jump", || focus::focus_jump(ix)) {
      Ok(found) => found,
      Err(err) => {
         log::warn!("focus list: {err}, focus-list is off");
         return;
      },
   };
   let Some(holds) = image.read_usize(found.holds).filter(|&holds| holds != 0) else {
      log::warn!("focus list: the section check's slot @ {:#x} is empty", found.holds);
      return;
   };
   // SAFETY: runs before Discord's threads, and the detour has the jump's
   // ABI.
   let original = unsafe {
      crate::hook::<JumpFn>(
         image,
         found.jump,
         jump_detour as *const () as usize,
         "focus list: jump hook failed",
      )
   };
   let Some(jump) = original else { return };
   // SAFETY: the locator read these as functions with these signatures.
   let found_fns = unsafe {
      Found {
         jump,
         sections: std::mem::transmute::<usize, SectionsFn>(found.sections),
         holds: std::mem::transmute::<usize, HoldsFn>(holds),
         drop: std::mem::transmute::<usize, DropFn>(found.drop),
         keyboard: std::mem::transmute::<usize, KeyboardFn>(found.keyboard),
      }
   };
   let _ = FOUND.set(found_fns);
   log::info!("focus list: hooked the jump @ {:#x}", found.jump);
}

/// Queues `list` and presses F6, which the detour turns into a jump to it,
/// and waits to hear that the focus is there. `Failed` when the list is not
/// on screen or the jump did not come in time. Runs on the plugins' thread,
/// never Discord's, which the wait would hold up.
pub fn focus_list(list: FocusList) -> Result<(), UiRefusal> {
   if FOUND.get().is_none() {
      return Err(UiRefusal::NotFoundInThisBuild);
   }
   let call = CALLS.fetch_add(1, Ordering::Relaxed) + 1;
   queue_and_press(Queued {
      call,
      list,
      at: Instant::now(),
      keyboard: false,
      jumps: 0,
   })?;
   match wait_for(call, WAIT) {
      Some(Outcome::Focused) => Ok(()),
      Some(Outcome::NotShown) => Err(UiRefusal::Failed),
      None => {
         // Stop its F6s: a later one must not steer the user's own F6 or
         // take the queue from a newer call.
         CALLS.fetch_add(1, Ordering::Relaxed);
         log::info!("focus list: the focus did not reach the {list:?} list in {WAIT:?}");
         Err(UiRefusal::Failed)
      },
   }
}

/// Whether `call` is the newest call and has not given up waiting.
fn current(call: u64) -> bool {
   CALLS.load(Ordering::Relaxed) == call
}

/// What the jump did for `call`, waiting up to `wait`.
fn wait_for(call: u64, wait: Duration) -> Option<Outcome> {
   let last = *SETTLED
      .wait_timeout_while(
         OUTCOME.lock().unwrap_or_else(PoisonError::into_inner),
         wait,
         |outcome| !matches!(*outcome, Some((settled, _)) if settled == call),
      )
      .unwrap_or_else(PoisonError::into_inner)
      .0;
   last.filter(|&(settled, _)| settled == call).map(|(_, outcome)| outcome)
}

/// Tells the call waiting on `call` what the jump did.
fn settle(call: u64, outcome: Outcome) {
   *OUTCOME.lock().unwrap_or_else(PoisonError::into_inner) = Some((call, outcome));
   SETTLED.notify_all();
}

fn queue_and_press(queued: Queued) -> Result<(), UiRefusal> {
   *QUEUED.lock().unwrap_or_else(PoisonError::into_inner) = Some(queued);
   IN_FLIGHT
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .pressed(Instant::now());
   crate::shortcuts::linux::send_code(F6, 0).inspect_err(|_| {
      IN_FLIGHT.lock().unwrap_or_else(PoisonError::into_inner).unsent();
      QUEUED.lock().unwrap_or_else(PoisonError::into_inner).take();
   })
}

/// The list the F6 reaching the jump at `now` is for, taken off the queue:
/// for one of this module's own (`ours`), the queued list whatever its age,
/// as a stalled Discord brings it late; for the user's, only a fresh one.
fn take_for(queued: &mut Option<Queued>, ours: bool, now: Instant) -> Option<Queued> {
   if ours { queued.take() } else { take_queued(queued, now) }
}

/// Presses F6 for `queued` again after `delay`, off Discord's thread, which
/// the detour runs on and must not hold up.
fn press_after(queued: Queued, delay: Duration) {
   std::thread::spawn(move || {
      std::thread::sleep(delay);
      if !current(queued.call) {
         return;
      }
      let next = Queued {
         at: Instant::now(),
         ..queued
      };
      if let Err(err) = queue_and_press(next) {
         log::warn!("focus list: F6 again: {err:?}");
         settle(queued.call, Outcome::NotShown);
      }
   });
}

/// The list queued if it is still due at `now`, taken off the queue.
fn take_queued(queued: &mut Option<Queued>, now: Instant) -> Option<Queued> {
   queued
      .take()
      .filter(|queued| now.saturating_duration_since(queued.at) <= STALE)
}

/// Whether the jump is hooked, so [`press_jump`] reaches its detour.
pub fn hooked() -> bool {
   FOUND.get().is_some()
}

/// Presses F6 for a call of another module that the detour hands Discord's
/// window and app ([`crate::reactions::picker::on_jump`]).
pub fn press_jump() -> Result<(), UiRefusal> {
   crate::shortcuts::linux::send_code(F6, 0)
}

unsafe extern "C" fn jump_detour(forward: bool, window: usize, app: usize) -> bool {
   let found = FOUND.get().expect("the detour only runs once FOUND is set");
   if crate::reactions::picker::on_jump(window, app) || crate::media_viewer::on_jump(window, app) {
      return true;
   }
   let now = Instant::now();
   let ours = IN_FLIGHT
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .arrived(now);
   let queued = take_for(&mut QUEUED.lock().unwrap_or_else(PoisonError::into_inner), ours, now)
      .filter(|queued| current(queued.call));
   let Some(queued) = queued else {
      if ours {
         // A late F6 of a call that gave up, or one whose list an earlier
         // F6 took: Phoenix's own jump would move the focus on.
         log::info!("focus list: dropped a late F6 of its own");
         return true;
      }
      // SAFETY: the jump's own arguments.
      return unsafe { (found.jump)(forward, window, app) };
   };
   let list = queued.list;
   let mut sections = Sections {
      cap: 0,
      ptr: std::ptr::null_mut(),
      len: 0,
   };
   // SAFETY: the gathering's own arguments, the window and app the jump got.
   unsafe { (found.sections)(&raw mut sections, window, app) };
   if sections.cap == usize::MAX {
      // Phoenix gathers no sections while the window's keyboard navigation
      // is off (after a click, or once a closed page or a quick switcher
      // moved the focus), and F6 alone does not turn it on. Turn it on as
      // Phoenix does, then press F6 again once Discord has had a frame with
      // it: an F6 at once still finds none.
      if !queued.keyboard {
         // SAFETY: the window and app the jump got, and the setter's own
         // `on`.
         unsafe { (found.keyboard)(true, window, app) };
         press_after(
            Queued {
               keyboard: true,
               ..queued
            },
            KEYBOARD_AFTER,
         );
         return true;
      }
      log::info!("focus list: the window has no jump sections");
      settle(queued.call, Outcome::NotShown);
      return false;
   }
   let len = sections.len;
   let held = (0..len).find(|&index| {
      // SAFETY: `index` is below the vector's length, and each section starts
      // with its focus handle, which the check reads with the jump's window
      // and app.
      unsafe { (found.holds)(sections.ptr.add(index * SECTION), window, app) }
   });
   // SAFETY: the vector the gathering filled, dropped once.
   unsafe { (found.drop)(&raw mut sections) };
   let Some(target) = pick(list, len) else {
      log::info!("focus list: no {list:?} among the window's {len} jump sections");
      settle(queued.call, Outcome::NotShown);
      return true;
   };
   if held == Some(target) {
      log::info!(
         "focus list: {list:?}, section {target} of {len}, holds the focus after {} jumps",
         queued.jumps
      );
      settle(queued.call, Outcome::Focused);
      return true;
   }
   if queued.jumps >= MOST_JUMPS {
      log::info!("focus list: {list:?} does not hold the focus after {MOST_JUMPS} jumps");
      settle(queued.call, Outcome::NotShown);
      return true;
   }
   // One of Phoenix's own jumps per F6: it focuses each section its own way
   // (its ringed row, a remembered one, a handle), some only by the next
   // frame, so several jumps at once can start from where the focus was and
   // all land on the same section. The next F6 asks again where it is.
   // SAFETY: the jump's own arguments.
   unsafe { (found.jump)(toward(held, target, len), window, app) };
   press_after(
      Queued {
         jumps: queued.jumps + 1,
         ..queued
      },
      JUMP_AFTER,
   );
   true
}

/// The section of `list` among `len` jump sections. Phoenix gathers them in
/// the window's layout order: the title bar, the server list, the channel
/// list (or the DMs, or another list beside the servers), the account panel,
/// the chat (or the page open), then the member list when it is shown.
const fn pick(list: FocusList, len: usize) -> Option<usize> {
   /// The sections before the member list's when it is shown.
   const MEMBERS: usize = 5;
   let index = match list {
      FocusList::Servers => 1,
      FocusList::Channels => 2,
      FocusList::Members => MEMBERS,
   };
   // Favorites has no channel list section, only the title bar, the server
   // list and the account panel: a channel list needs the account panel after
   // it, so the panel is not taken for one. The member list is taken only in
   // a window with exactly its six sections: a seventh (a thread beside the
   // chat) would leave it unclear which is which.
   let shown = match list {
      FocusList::Servers => len >= 2,
      FocusList::Channels => len >= 4,
      FocusList::Members => len == MEMBERS + 1,
   };
   if shown { Some(index) } else { None }
}

/// Whether to jump forward (F6) rather than back (Shift+F6) from section
/// `held` to `target` among `len`: whichever way is shorter, forward on a
/// tie, and forward when no section holds the focus, where it lands on the
/// first.
const fn toward(held: Option<usize>, target: usize, len: usize) -> bool {
   match held {
      None => true,
      Some(held) => (target + len - held) % len <= (held + len - target) % len,
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   /// A server's channel with the member list shown, as Phoenix Linux
   /// gathered it on 2026-12-07: the title bar, the servers, the channels,
   /// the account panel, the chat and the members.
   const SERVER_WITH_MEMBERS: usize = 6;
   /// The same without the member list.
   const SERVER: usize = 5;
   /// Friends: the title bar, the servers, the DMs and the account panel.
   const FRIENDS: usize = 4;
   /// Favorites with nothing in it.
   const FAVORITES: usize = 3;

   #[test]
   fn each_list_is_its_place_in_the_layout() {
      assert_eq!(pick(FocusList::Servers, SERVER_WITH_MEMBERS), Some(1));
      assert_eq!(pick(FocusList::Channels, SERVER_WITH_MEMBERS), Some(2));
      assert_eq!(pick(FocusList::Members, SERVER_WITH_MEMBERS), Some(5));
      assert_eq!(pick(FocusList::Channels, FRIENDS), Some(2));
   }

   #[test]
   fn a_list_not_shown_is_none() {
      assert_eq!(pick(FocusList::Members, SERVER), None);
      assert_eq!(pick(FocusList::Members, FRIENDS), None);
      assert_eq!(pick(FocusList::Servers, 0), None);
      // Favorites: the title bar, the servers and the account panel.
      assert_eq!(pick(FocusList::Channels, FAVORITES), None);
      assert_eq!(pick(FocusList::Servers, FAVORITES), Some(1));
      // A seventh section beside them: which one the members are is unclear.
      assert_eq!(pick(FocusList::Members, SERVER_WITH_MEMBERS + 1), None);
   }

   #[test]
   fn each_jump_goes_the_shorter_way() {
      // From the chat back to the channels, not on past the members.
      assert!(!toward(Some(4), 2, SERVER_WITH_MEMBERS));
      // From the members on to the servers, past the title bar.
      assert!(toward(Some(5), 1, SERVER_WITH_MEMBERS));
      // From the title bar to the servers.
      assert!(toward(Some(0), 1, SERVER));
      // With no section focused, forward: the first jump lands on the title
      // bar.
      assert!(toward(None, 2, SERVER));
   }

   #[test]
   fn a_stale_list_is_dropped() {
      let then = Instant::now();
      let mut queued = Some(Queued {
         call:     1,
         list:     FocusList::Channels,
         at:       then,
         keyboard: false,
         jumps:    0,
      });
      assert_eq!(take_queued(&mut queued, then + Duration::from_secs(2)), None);
      assert!(queued.is_none());
   }

   #[test]
   fn a_fresh_list_is_taken_once() {
      let now = Instant::now();
      let fresh = Queued {
         call:     2,
         list:     FocusList::Members,
         at:       now,
         keyboard: true,
         jumps:    3,
      };
      let mut queued = Some(fresh);
      assert_eq!(take_queued(&mut queued, now), Some(fresh));
      assert_eq!(take_queued(&mut queued, now), None);
   }

   #[test]
   fn each_f6_of_its_own_is_known_once() {
      let then = Instant::now();
      let mut in_flight = InFlight::new();
      // The user's F6, with none of its own in flight.
      assert!(!in_flight.arrived(then));
      in_flight.pressed(then);
      in_flight.pressed(then);
      // Both come after a 5 s stall: still its own.
      assert!(in_flight.arrived(then + Duration::from_secs(5)));
      assert!(in_flight.arrived(then + Duration::from_secs(5)));
      assert!(!in_flight.arrived(then + Duration::from_secs(5)));
   }

   #[test]
   fn an_f6_that_never_came_is_forgotten() {
      let then = Instant::now();
      let mut in_flight = InFlight::new();
      in_flight.pressed(then);
      // Past OURS_FOR: the user's F6, and the count starts over.
      assert!(!in_flight.arrived(then + OURS_FOR + Duration::from_millis(1)));
      assert_eq!(in_flight, InFlight::new());
   }

   #[test]
   fn an_f6_that_never_came_is_forgotten_after_the_last_press() {
      let then = Instant::now();
      let mut in_flight = InFlight::new();
      // One that never came, then presses every 2 s whose F6s each come:
      // which of them never came cannot be told, so one stays counted.
      in_flight.pressed(then);
      let mut last = then;
      for step in 1..=6 {
         last = then + Duration::from_secs(2 * step);
         in_flight.pressed(last);
         assert!(in_flight.arrived(last));
      }
      // OURS_FOR after the last press it is forgotten: the user's F6.
      assert!(!in_flight.arrived(last + OURS_FOR + Duration::from_millis(1)));
   }

   #[test]
   fn an_f6_that_could_not_be_sent_is_not_in_flight() {
      let now = Instant::now();
      let mut in_flight = InFlight::new();
      in_flight.pressed(now);
      in_flight.unsent();
      assert!(!in_flight.arrived(now));
   }

   #[test]
   fn a_late_f6_of_its_own_takes_the_list_however_old() {
      let then = Instant::now();
      let late = then + Duration::from_secs(3);
      let list = Queued {
         call:     4,
         list:     FocusList::Servers,
         at:       then,
         keyboard: false,
         jumps:    1,
      };
      let mut queued = Some(list);
      assert_eq!(take_for(&mut queued, true, late), Some(list));
      assert!(queued.is_none());
      // The user's F6 as late does not steer it.
      let mut queued = Some(list);
      assert_eq!(take_for(&mut queued, false, late), None);
   }

   #[test]
   fn a_call_hears_only_its_own_outcome() {
      let short = Duration::from_millis(100);
      settle(7, Outcome::NotShown);
      assert_eq!(wait_for(7, short), Some(Outcome::NotShown));
      // An older call's outcome is not this call's: it waits, then hears none.
      assert_eq!(wait_for(8, short), None);
      let waiting = std::thread::spawn(|| wait_for(9, WAIT));
      std::thread::sleep(Duration::from_millis(50));
      settle(9, Outcome::Focused);
      assert_eq!(waiting.join().ok().flatten(), Some(Outcome::Focused));
   }
}
