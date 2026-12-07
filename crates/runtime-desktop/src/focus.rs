//! Puts Phoenix's keyboard focus in a list, for `ui.focus-list`
//! ([`phoenix_sigs::locate::focus`]).
//!
//! A call queues the list and presses F6, Phoenix's next jump section. The
//! detour on the jump finds the list's section among the window's and runs
//! Phoenix's own jump until the focus is there, so it lands on the list's own
//! focus stop and rings a row (the open channel, a server) without opening
//! it. Linux only, like the locator and the key it sends.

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

/// F6's evdev code, Phoenix's next jump section.
const F6: u32 = 64;

/// How long after a first F6 that found no sections the second is pressed:
/// a few frames, so Discord has drawn its sections by then.
const AGAIN_AFTER: Duration = Duration::from_millis(150);

/// The size of one section in the vector the jump gathers.
const SECTION: usize = 0x38;

/// A list whose F6 has not reached the jump by now never will, so it is
/// dropped rather than steering a later F6 the user presses.
const STALE: Duration = Duration::from_secs(1);

/// How long a call waits to hear whether the focus reached its list: past
/// the second F6 of a first call, and short of [`STALE`].
const WAIT: Duration = Duration::from_millis(600);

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
}

static FOUND: OnceLock<Found> = OnceLock::new();

/// A list waiting for its F6 to reach the jump.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Queued {
   /// Which call it is, so it hears its own outcome.
   call:  u64,
   list:  FocusList,
   at:    Instant,
   /// Whether F6 was pressed a second time for it: Phoenix gathers no
   /// sections until the first F6 has turned its keyboard navigation on.
   again: bool,
}

static QUEUED: Mutex<Option<Queued>> = Mutex::new(None);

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
      again: false,
   })?;
   match wait_for(call) {
      Some(Outcome::Focused) => Ok(()),
      Some(Outcome::NotShown) => Err(UiRefusal::Failed),
      None => {
         log::info!("focus list: F6 did not reach the jump in {WAIT:?}");
         Err(UiRefusal::Failed)
      },
   }
}

/// What the jump did for `call`, waiting up to [`WAIT`].
fn wait_for(call: u64) -> Option<Outcome> {
   let outcome = OUTCOME.lock().unwrap_or_else(PoisonError::into_inner);
   let (outcome, _) = SETTLED
      .wait_timeout_while(outcome, WAIT, |outcome| {
         !matches!(*outcome, Some((settled, _)) if settled == call)
      })
      .unwrap_or_else(PoisonError::into_inner);
   outcome.filter(|&(settled, _)| settled == call).map(|(_, outcome)| outcome)
}

/// Tells the call waiting on `call` what the jump did.
fn settle(call: u64, outcome: Outcome) {
   *OUTCOME.lock().unwrap_or_else(PoisonError::into_inner) = Some((call, outcome));
   SETTLED.notify_all();
}

fn queue_and_press(queued: Queued) -> Result<(), UiRefusal> {
   *QUEUED.lock().unwrap_or_else(PoisonError::into_inner) = Some(queued);
   crate::shortcuts::linux::send_code(F6, 0).inspect_err(|_| {
      QUEUED.lock().unwrap_or_else(PoisonError::into_inner).take();
   })
}

/// The list queued if it is still due at `now`, taken off the queue.
fn take_queued(queued: &mut Option<Queued>, now: Instant) -> Option<Queued> {
   queued
      .take()
      .filter(|queued| now.saturating_duration_since(queued.at) <= STALE)
}

unsafe extern "C" fn jump_detour(forward: bool, window: usize, app: usize) -> bool {
   let found = FOUND.get().expect("the detour only runs once FOUND is set");
   let queued = take_queued(
      &mut QUEUED.lock().unwrap_or_else(PoisonError::into_inner),
      Instant::now(),
   );
   let Some(queued) = queued else {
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
      // The first F6 since Discord started turns its keyboard navigation on
      // and finds no sections; they are there for the next.
      if !queued.again {
         // Pressed at once, the second F6 comes before Discord has drawn a
         // frame with its sections, and finds none either.
         std::thread::spawn(move || {
            std::thread::sleep(AGAIN_AFTER);
            let again = Queued {
               at: Instant::now(),
               again: true,
               ..queued
            };
            if let Err(err) = queue_and_press(again) {
               log::warn!("focus list: F6 again: {err:?}");
               settle(queued.call, Outcome::NotShown);
            }
         });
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
   // Phoenix's own jump, as often as it takes to reach the target: it focuses
   // each section its own way (its ringed row, a remembered one, a handle).
   for _ in 0..steps(held, target, len) {
      // SAFETY: the jump's own arguments.
      unsafe { (found.jump)(true, window, app) };
   }
   settle(queued.call, Outcome::Focused);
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
   // it, so the panel is not taken for one.
   let least = match list {
      FocusList::Servers => 2,
      FocusList::Channels => 4,
      FocusList::Members => MEMBERS + 1,
   };
   if len >= least { Some(index) } else { None }
}

/// How many forward jumps take the focus from section `held` (none when no
/// section holds it, where the first jump lands on the first) to `target`.
const fn steps(held: Option<usize>, target: usize, len: usize) -> usize {
   match held {
      None => target + 1,
      Some(held) => (target + len - held) % len,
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
   }

   #[test]
   fn steps_go_forward_and_wrap() {
      // From the chat to the channels, past the members and the title bar.
      assert_eq!(steps(Some(4), 2, SERVER_WITH_MEMBERS), 4);
      // From the title bar to the servers.
      assert_eq!(steps(Some(0), 1, SERVER), 1);
      // Nothing to do where the focus already is.
      assert_eq!(steps(Some(2), 2, SERVER), 0);
      // With no section focused the first jump lands on the title bar.
      assert_eq!(steps(None, 2, SERVER), 3);
   }

   #[test]
   fn a_stale_list_is_dropped() {
      let then = Instant::now();
      let mut queued = Some(Queued {
         call:  1,
         list:  FocusList::Channels,
         at:    then,
         again: false,
      });
      assert_eq!(take_queued(&mut queued, then + Duration::from_secs(2)), None);
      assert!(queued.is_none());
   }

   #[test]
   fn a_fresh_list_is_taken_once() {
      let now = Instant::now();
      let fresh = Queued {
         call:  2,
         list:  FocusList::Members,
         at:    now,
         again: true,
      };
      let mut queued = Some(fresh);
      assert_eq!(take_queued(&mut queued, now), Some(fresh));
      assert_eq!(take_queued(&mut queued, now), None);
   }

   #[test]
   fn a_call_hears_only_its_own_outcome() {
      settle(7, Outcome::NotShown);
      assert_eq!(wait_for(7), Some(Outcome::NotShown));
      // An older call's outcome is not this call's: it waits, then hears none.
      assert_eq!(wait_for(8), None);
      let waiting = std::thread::spawn(|| wait_for(9));
      std::thread::sleep(Duration::from_millis(50));
      settle(9, Outcome::Focused);
      assert_eq!(waiting.join().ok().flatten(), Some(Outcome::Focused));
   }
}
