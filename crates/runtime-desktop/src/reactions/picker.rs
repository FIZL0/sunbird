//! Opens Discord's own reaction picker on one message, for
//! `ui.open-reaction-picker` ([`phoenix_sigs::locate::reactions`]).
//!
//! The hover bar's Add Reaction button calls `at_point` on the chat pane with
//! the message and the button's bounds. That needs the pane leased with its
//! context, which only Discord's thread with its window and app can give. So
//! a call queues the message and presses F6, and the F6 jump's detour in
//! [`crate::focus`] hands the window and app here. Then the pane that drew
//! the message's row ([`crate::double_click::pane`]) is upgraded and updated
//! the way its Edit menu item does it ([`phoenix_sigs::locate::pane_update`]),
//! with a closure of ours that calls `at_point` anchored at the row's right
//! end. The call waits for that outcome. Linux only, like the locators and
//! the key it sends.
//!
//! `ui.reply-to` and `ui.edit-message` go the same way to Discord's message
//! command runner, which the menu's Reply, Edit and Shift+Delete run through
//! ([`phoenix_sigs::locate::chat::DeleteCommand`]).

use std::{
   panic::UnwindSafe,
   sync::{
      Condvar,
      Mutex,
      OnceLock,
      PoisonError,
      atomic::{
         AtomicU64,
         AtomicUsize,
         Ordering,
      },
   },
   time::{
      Duration,
      Instant,
   },
};

use phoenix_hook::image::Image;
use phoenix_runtime::UiRefusal;
use phoenix_sigs::locate::{
   pane_update::{
      self,
      PaneUpdate,
   },
   reaction_picker,
};

use crate::{
   delete_confirm::RunFn,
   double_click::pane::{
      self,
      HANDLE,
   },
   gpui::RcFnVtbl,
};

/// `WeakEntity<ChatPaneView>`, and an upgraded `Entity` of the same size.
type Handle = [u8; HANDLE];

/// `(out: &mut Option<Entity>, &WeakEntity)`.
type UpgradeFn = unsafe extern "C" fn(*mut Handle, *const Handle);
/// `(app, &Entity, location, location_len, closure, vtable)`.
type UpdateFn =
   unsafe extern "C" fn(usize, *const Handle, *const u8, usize, *mut Env, *const RcFnVtbl);
/// `(&mut Entity)`.
type ReleaseFn = unsafe extern "C" fn(*mut Handle);
/// `(chat, message_id, _, _, anchor: &Bounds<Pixels>, centered, window, cx)`.
type AtPointFn = unsafe extern "C" fn(*mut u8, u64, usize, usize, *const [f32; 4], u32, usize, *mut Cx);
/// A `dyn Any` vtable's `type_id`, `(out, self)`.
type TypeIdFn = unsafe extern "C" fn(*mut [u8; 16], *const u8);

/// The size of the hover bar's Add Reaction button, which the anchor copies.
const BUTTON: f32 = 28.0;
/// Reply's and Edit's numbers in the command runner, which
/// [`phoenix_sigs::locate::chat::pane_commands`] checks against the menu.
const REPLY: u8 = 0;
const EDIT: u8 = 1;
/// How far from the row's right end the anchor sits, about where the hover
/// bar puts the button.
const RIGHT_INSET: f32 = 44.0;

/// A message whose F6 has not reached the jump by now never will, so it is
/// dropped rather than taking a later F6 the user presses. Past [`WAIT`], so
/// an F6 that comes after its call gave up is still swallowed and moves no
/// focus.
const STALE: Duration = Duration::from_secs(2);
/// How long a call waits for Discord's thread to take it.
const WAIT: Duration = Duration::from_millis(1000);
/// How long a call Discord's thread took waits for its outcome. The act can
/// no longer be called off, and that thread has been seen to hang 1.3 s in it
/// under load, so only a Discord that is stuck runs this out: the call then
/// fails, though the act may still end.
const TAKEN_WAIT: Duration = Duration::from_secs(10);
/// How long a call waits for the picker's `open` once `at_point` returned
/// without it. Discord 2.0.101652 runs `open` later on the same thread, in an
/// update of its own; 2.0.100825 runs it inside `at_point`. Well past the
/// 1.3 s hang seen under load, and short of [`TAKEN_WAIT`], as a picker that
/// never opens runs this out.
const OPEN_WAIT: Duration = Duration::from_secs(5);

/// Where the panic message of a failed update points, as Discord passes its
/// own source location.
const LOCATION: &str = "sunbird/reactions/picker.rs";

/// A `dyn Any` vtable's size and `type_id` slots.
const SIZE: usize = 1;
const TYPE_ID: usize = 3;

/// The most of a pane to search for a message id; 2.0.101652's is 0x2380.
const MAX_PANE: usize = 0x10000;

struct Found {
   upgrade:   UpgradeFn,
   update:    UpdateFn,
   release:   ReleaseFn,
   at_point:  AtPointFn,
   pane_type: [u8; 16],
}

static FOUND: OnceLock<Found> = OnceLock::new();

/// What a call wants done with a message in its chat pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
   Pick,
   Reply { ping: bool },
   Edit,
}

impl Act {
   /// Its number in the command runner, with the runner's Shift held, which
   /// leaves the ping out of a reply. None for the picker, which is no message
   /// command.
   const fn command(self) -> Option<(u8, bool)> {
      match self {
         Self::Pick => None,
         Self::Reply { ping } => Some((REPLY, !ping)),
         Self::Edit => Some((EDIT, false)),
      }
   }
}

/// [`Act`] with what the leased pane needs for it.
#[derive(Clone, Copy)]
enum Work {
   Pick { anchor: [f32; 4] },
   Command { run: RunFn, command: u8, shift: bool },
}

/// The closure the update calls. It is never copied or dropped by Discord:
/// the update borrows it as `&mut dyn FnMut`.
#[repr(C)]
struct Env {
   message: u64,
   window:  usize,
   work:    Work,
   /// The pane's handle, which the context carries.
   weak:    Handle,
   /// Whether the closure found the pane and did its work.
   ran:     bool,
   /// Whether the pane has the message open to edit after [`Act::Edit`].
   editing: bool,
}

/// `gpui::Context<ChatPaneView>`: the app, then the pane's weak handle.
#[repr(C)]
struct Cx {
   app:  usize,
   weak: Handle,
}

static ENV_VTBL: RcFnVtbl = RcFnVtbl::sized(
   picker_closure as *const std::ffi::c_void,
   size_of::<Env>(),
   align_of::<Env>(),
);

/// A message waiting for its F6 to reach the jump.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Queued {
   call:    u64,
   message: u64,
   act:     Act,
   at:      Instant,
}

static QUEUED: Mutex<Option<Queued>> = Mutex::new(None);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
   Done,
   Failed,
}

static CALLS: AtomicU64 = AtomicU64::new(0);

/// How far Discord's thread is with the last call it took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
   Taken,
   /// `at_point` ran for this message, and the picker's `open` is yet to.
   Opening(u64),
   Settled(Outcome),
}

/// The last call Discord's thread took. A call is taken and gives up under
/// this lock, so it never does both.
static STAGE: Mutex<Option<(u64, Stage)>> = Mutex::new(None);
static SETTLED: Condvar = Condvar::new();

/// `open(chat, message_id, cx)`, forwarded with every argument register.
type OpenFn = unsafe extern "C" fn(usize, u64, usize, usize, usize, usize) -> usize;

/// `open` past its hook.
static OPEN: OnceLock<OpenFn> = OnceLock::new();

/// The message the picker's `open` last ran with, 0 for none since the last
/// call: what tells a call the picker opened.
static OPENED_ON: AtomicU64 = AtomicU64::new(0);

/// Notes the message the picker opens on, for [`act_now`] to confirm, and
/// settles a call that waits for it.
unsafe extern "C" fn open_detour(
   chat: usize,
   message: u64,
   a2: usize,
   a3: usize,
   a4: usize,
   a5: usize,
) -> usize {
   OPENED_ON.store(message, Ordering::Relaxed);
   let open = OPEN.get().expect("the detour only runs once OPEN is set");
   // SAFETY: the open's own arguments, forwarded as they came.
   let answer = unsafe { open(chat, message, a2, a3, a4, a5) };
   opened_late(message);
   answer
}

/// Settles the call whose `at_point` returned before the picker opened on
/// `message`, if one waits for it.
fn opened_late(message: u64) {
   let mut stage = STAGE.lock().unwrap_or_else(PoisonError::into_inner);
   let Some((call, Stage::Opening(of))) = *stage else {
      return;
   };
   if of != message {
      return;
   }
   *stage = Some((call, Stage::Settled(Outcome::Done)));
   drop(stage);
   SETTLED.notify_all();
   log::info!("reaction picker: opened on message {message}, after at_point returned");
}

/// Finds the picker and the pane's update and hooks the picker's `open`,
/// from [`crate::prepare`] before Discord's threads run, after
/// [`crate::double_click::pane::install`].
pub fn install(image: &Image<'static>, ix: &crate::located::LazyIndex<'_>) {
   let picker = match crate::located::get("reactions::reaction_picker", || {
      reaction_picker::reaction_picker(ix)
   }) {
      Ok(found) => found,
      Err(err) => {
         log::warn!("reaction picker: {err}, ui.open-reaction-picker is off");
         return;
      },
   };
   let (Some(edit), Some(pane_type)) = (pane::edit_handler(), pane::pane_type()) else {
      log::warn!("reaction picker: no chat pane commands, ui.open-reaction-picker is off");
      return;
   };
   let update = match crate::located::get("pane_update::pane_update", || {
      pane_update::pane_update(ix, edit)
   }) {
      Ok(found) => found,
      Err(err) => {
         log::warn!("reaction picker: {err}, ui.open-reaction-picker is off");
         return;
      },
   };
   let PaneUpdate {
      upgrade,
      update,
      release,
   } = update;
   // SAFETY: runs before Discord's threads, and the detour forwards every
   // argument register `open` could read and its return.
   let original = unsafe {
      crate::hook::<OpenFn>(
         image,
         picker.open,
         open_detour as *const () as usize,
         "reaction picker: open hook failed",
      )
   };
   let Some(open) = original else { return };
   let _ = OPEN.set(open);
   // SAFETY: functions of these signatures, located by sigs.
   let found = unsafe {
      Found {
         upgrade: std::mem::transmute::<usize, UpgradeFn>(upgrade),
         update: std::mem::transmute::<usize, UpdateFn>(update),
         release: std::mem::transmute::<usize, ReleaseFn>(release),
         at_point: std::mem::transmute::<usize, AtPointFn>(picker.at_point),
         pane_type,
      }
   };
   let _ = FOUND.set(found);
   log::info!("reaction picker: at_point @ {:#x}, pane update @ {update:#x}", picker.at_point);
}

/// Opens the reaction picker on `message`, waiting for Discord's thread to
/// do it. Runs on the plugins' thread, never Discord's, which the wait would
/// hold up.
pub fn open(message: u64) -> Result<(), UiRefusal> {
   ask(message, Act::Pick)
}

/// Puts a reply to `message` in its message box as the menu's Reply does,
/// with Discord's ping of its author or without. Waits like [`open`].
pub fn reply(message: u64, ping: bool) -> Result<(), UiRefusal> {
   command(message, Act::Reply { ping })
}

/// Opens `message` to edit in its row as the menu's Edit does. Waits like
/// [`open`].
pub fn edit(message: u64) -> Result<(), UiRefusal> {
   command(message, Act::Edit)
}

fn command(message: u64, act: Act) -> Result<(), UiRefusal> {
   if crate::delete_confirm::runner().is_none() {
      return Err(UiRefusal::NotFoundInThisBuild);
   }
   ask(message, act)
}

/// Queues `act` on `message` for the F6 it sends, and waits for the outcome.
fn ask(message: u64, act: Act) -> Result<(), UiRefusal> {
   if FOUND.get().is_none() || !crate::focus::hooked() {
      return Err(UiRefusal::NotFoundInThisBuild);
   }
   let call = CALLS.fetch_add(1, Ordering::Relaxed) + 1;
   *QUEUED.lock().unwrap_or_else(PoisonError::into_inner) = Some(Queued {
      call,
      message,
      act,
      at: Instant::now(),
   });
   if let Err(err) = crate::focus::press_jump() {
      QUEUED.lock().unwrap_or_else(PoisonError::into_inner).take();
      return Err(err);
   }
   answer(call, WAIT)
}

/// What the call tells its plugin: its outcome, or a failure when Discord's
/// thread did not take it within `wait`.
fn answer(call: u64, wait: Duration) -> Result<(), UiRefusal> {
   match wait_for(call, wait) {
      Some(Outcome::Done) => Ok(()),
      Some(Outcome::Failed) => Err(UiRefusal::Failed),
      None => {
         log::info!("reaction picker: Discord did not take the call in {wait:?}, or hung in it");
         Err(UiRefusal::Failed)
      },
   }
}

/// The outcome of `call`, None once it gave up.
fn wait_for(call: u64, wait: Duration) -> Option<Outcome> {
   let settled = |stage: &Option<(u64, Stage)>| match *stage {
      Some((of, Stage::Settled(outcome))) if of == call => Some(outcome),
      _ => None,
   };
   let opening = |stage: &Option<(u64, Stage)>| {
      matches!(*stage, Some((of, Stage::Opening(_))) if of == call)
   };
   // Each wait ends when the call settles or `at_point` returned with the
   // picker still to open, which has a wait of its own.
   let wait_on = |stage, wait| {
      SETTLED
         .wait_timeout_while(stage, wait, |stage| settled(stage).is_none() && !opening(stage))
         .unwrap_or_else(PoisonError::into_inner)
         .0
   };
   let mut stage = wait_on(STAGE.lock().unwrap_or_else(PoisonError::into_inner), wait);
   if *stage == Some((call, Stage::Taken)) {
      stage = wait_on(stage, TAKEN_WAIT);
   }
   if let Some((of, Stage::Opening(message))) = *stage
      && of == call
   {
      stage = SETTLED
         .wait_timeout_while(stage, OPEN_WAIT, |stage| settled(stage).is_none())
         .unwrap_or_else(PoisonError::into_inner)
         .0;
      if opening(&stage) {
         log::info!("reaction picker: at_point ran, but the picker did not open on {message}");
         *stage = Some((call, Stage::Settled(Outcome::Failed)));
      }
   }
   let outcome = settled(&stage);
   if outcome.is_none() {
      // An F6 that has not come stays queued until it is stale, so if it
      // comes late it is swallowed, but opens nothing for a call that
      // already failed.
      CALLS.fetch_add(1, Ordering::Relaxed);
   }
   drop(stage);
   outcome
}

/// Takes `call` for Discord's thread, unless it gave up.
fn take(call: u64) -> bool {
   let mut stage = STAGE.lock().unwrap_or_else(PoisonError::into_inner);
   let wanted = CALLS.load(Ordering::Relaxed) == call;
   if wanted {
      *stage = Some((call, Stage::Taken));
   }
   wanted
}

fn reach(call: u64, stage: Stage) {
   *STAGE.lock().unwrap_or_else(PoisonError::into_inner) = Some((call, stage));
   SETTLED.notify_all();
}

/// The message queued if it is still due at `now`, taken off the queue.
fn take_queued(queued: &mut Option<Queued>, now: Instant) -> Option<Queued> {
   queued
      .take()
      .filter(|queued| now.saturating_duration_since(queued.at) <= STALE)
}

/// Where the picker is anchored for a row drawn at `row` (`[x, y, width,
/// height]` in window pixels): a button-sized box at the row's top right,
/// where the hover bar's Add Reaction button sits.
fn anchor(row: [f32; 4]) -> [f32; 4] {
   let [x, y, width, _] = row;
   [(x + width - RIGHT_INSET).max(x), y, BUTTON, BUTTON]
}

/// Opens the queued message's picker with the F6 jump's window and app, from
/// its detour on Discord's thread. False when nothing is queued, so the jump
/// runs as usual.
pub fn on_jump(window: usize, app: usize) -> bool {
   let Some(found) = FOUND.get() else {
      return false;
   };
   let Some(queued) = take_queued(
      &mut QUEUED.lock().unwrap_or_else(PoisonError::into_inner),
      Instant::now(),
   ) else {
      return false;
   };
   run(queued.call, || act_now(found, queued, window, app));
   true
}

/// Runs `act` for `call` and notes the stage it reached, unless the call gave
/// up.
fn run(call: u64, act: impl FnOnce() -> Stage + UnwindSafe) {
   if !take(call) {
      log::info!("reaction picker: an F6 came after its call gave up, swallowed");
      return;
   }
   reach(call, std::panic::catch_unwind(act).unwrap_or(Stage::Settled(Outcome::Failed)));
}

fn act_now(found: &Found, queued: Queued, window: usize, app: usize) -> Stage {
   let Queued { message, act, .. } = queued;
   let Some(weak) = pane::handle(message) else {
      log::info!("reaction picker: no chat pane drew message {message}'s row");
      return Stage::Settled(Outcome::Failed);
   };
   let work = match act.command() {
      None => {
         let Some(row) = crate::row_place::bounds(message) else {
            log::info!("reaction picker: message {message}'s row has no place on screen");
            return Stage::Settled(Outcome::Failed);
         };
         Work::Pick {
            anchor: anchor(row),
         }
      },
      Some((command, shift)) => {
         let Some(run) = crate::delete_confirm::runner() else {
            return Stage::Settled(Outcome::Failed);
         };
         Work::Command { run, command, shift }
      },
   };
   let mut entity: Handle = [0; HANDLE];
   // SAFETY: the upgrade's own arguments: an out slot the size of its
   // `Option<Entity>` and a copy of the pane's weak handle, which it only
   // reads and counts up from.
   unsafe { (found.upgrade)(&raw mut entity, &raw const weak) };
   // `None` is a zero entity id, as the Edit handler tests it.
   if entity[..4] == [0; 4] {
      log::info!("reaction picker: message {message}'s chat pane is gone");
      return Stage::Settled(Outcome::Failed);
   }
   let mut env = Env {
      message,
      window,
      work,
      weak,
      ran: false,
      editing: false,
   };
   OPENED_ON.store(0, Ordering::Relaxed);
   // SAFETY: the update the Edit handler makes: the app the jump got, the
   // upgraded entity, and a closure whose vtable's `call_mut` is
   // `picker_closure`, borrowed for the call. The upgrade is released once,
   // after it.
   unsafe {
      (found.update)(
         app,
         &raw const entity,
         LOCATION.as_ptr(),
         LOCATION.len(),
         &raw mut env,
         &raw const ENV_VTBL,
      );
      (found.release)(&raw mut entity);
   }
   match act {
      Act::Pick => {},
      // vimcord-check reads both lines.
      Act::Reply { ping } => {
         log::info!("reply: to message {message}, ping {ping}, ran {}", env.ran);
      },
      Act::Edit => {
         log::info!("edit: message {message}, ran {}, opened {}", env.ran, env.editing);
         return Stage::Settled(if env.editing { Outcome::Done } else { Outcome::Failed });
      },
   }
   if act != Act::Pick {
      return Stage::Settled(if env.ran { Outcome::Done } else { Outcome::Failed });
   }
   // Only a picker `open` ran on counts. It ran inside `at_point`, or runs
   // later on this thread, where [`open_detour`] settles the call.
   let opened = OPENED_ON.load(Ordering::Relaxed) == message;
   match (env.ran, opened) {
      (_, true) => {
         log::info!("reaction picker: opened on message {message}");
         Stage::Settled(Outcome::Done)
      },
      (true, false) => Stage::Opening(message),
      (false, false) => Stage::Settled(Outcome::Failed),
   }
}

/// Where a pane keeps the message it has open to edit, once an edit showed
/// it; `usize::MAX` before.
static EDIT_FIELD: AtomicUsize = AtomicUsize::new(usize::MAX);

/// The offsets in `pane` that hold `message`'s id.
fn places_of(pane: &[u8], message: u64) -> Vec<usize> {
   pane
      .chunks_exact(size_of::<u64>())
      .enumerate()
      .filter(|(_, word)| **word == message.to_ne_bytes())
      .map(|(index, _)| index * size_of::<u64>())
      .collect()
}

/// Whether Edit opened the message, from where the pane held its id `before`
/// and `after` the command, and where it keeps an edit's message (`field`)
/// once that is told. Discord runs Edit on a message it cannot edit (a
/// forwarded one of yours, another person's) without a word, and the pane
/// then takes no id; for one it opens, the pane holds the id when the command
/// returns. With `field` not known yet, an id held all along counts as an
/// edit that was open already.
fn edit_opened(field: Option<usize>, before: &[usize], after: &[usize]) -> (bool, Option<usize>) {
   if let Some(at) = field {
      return (after.contains(&at), field);
   }
   let mut new = after.iter().copied().filter(|at| !before.contains(at));
   let learned = match (new.next(), new.next()) {
      (Some(at), None) => Some(at),
      _ => None,
   };
   (!after.is_empty(), learned)
}

/// The update's `call_mut(closure, pane: &mut dyn Any, app)`, with the pane
/// leased.
unsafe extern "C" fn picker_closure(
   env: *mut Env,
   pane: *mut u8,
   any_vtable: *const usize,
   app: usize,
) {
   let Some(found) = FOUND.get() else { return };
   // SAFETY: the update passes the closure it was given, our `Env`, alive
   // and borrowed by nothing else for the call.
   let env = unsafe { &mut *env };
   let mut kind = [0u8; 16];
   // SAFETY: the leased pane comes as a `dyn Any`, whose vtable's `type_id`
   // writes its 16-byte type through the out pointer.
   unsafe {
      let type_id = std::mem::transmute::<usize, TypeIdFn>(any_vtable.add(TYPE_ID).read());
      type_id(&raw mut kind, pane);
   }
   if kind != found.pane_type {
      log::warn!("reaction picker: the updated entity is no chat pane");
      return;
   }
   let mut cx = Cx {
      app,
      weak: env.weak,
   };
   // SAFETY: a `dyn Any` vtable holds its type's size after its drop.
   let size = unsafe { any_vtable.add(SIZE).read() }.min(MAX_PANE);
   let message = env.message;
   let places = || {
      phoenix_hook::x86::read_memory(pane.addr(), size)
         .filter(|bytes| bytes.len() == size)
         .map(|bytes| places_of(&bytes, message))
   };
   let editing = matches!(env.work, Work::Command { command: EDIT, .. });
   let before = if editing { places() } else { None };
   match &env.work {
      // SAFETY: `at_point` as the hover bar calls it: the leased pane, the
      // message, no extras, the anchor's bounds, not centered, and the window
      // and the pane's context. The context's handle is a copy that holds no
      // count and is never dropped.
      Work::Pick { anchor } => unsafe {
         (found.at_point)(
            pane,
            env.message,
            0,
            0,
            &raw const *anchor,
            0,
            env.window,
            &raw mut cx,
         );
      },
      // SAFETY: the runner as the menu's Reply and Edit reach it, with the
      // same leased pane, window and context.
      Work::Command { run, command, shift } => unsafe {
         run(
            pane as usize,
            *command,
            env.message,
            *shift,
            env.window,
            (&raw mut cx) as usize,
         );
      },
   }
   if editing {
      if let (Some(before), Some(after)) = (before, places()) {
         let field = Some(EDIT_FIELD.load(Ordering::Relaxed)).filter(|&at| at != usize::MAX);
         let (opened, field) = edit_opened(field, &before, &after);
         env.editing = opened;
         EDIT_FIELD.store(field.unwrap_or(usize::MAX), Ordering::Relaxed);
      } else {
         log::warn!("edit: the chat pane could not be read, so the edit counts as open");
         env.editing = true;
      }
   }
   env.ran = true;
}

#[cfg(test)]
mod tests {
   use std::{
      sync::{
         atomic::Ordering,
         mpsc,
      },
      thread,
      time::{
         Duration,
         Instant,
      },
   };

   use super::{
      Act,
      BUTTON,
      CALLS,
      Outcome,
      Queued,
      STALE,
      Stage,
      anchor,
      answer,
      edit_opened,
      opened_late,
      places_of,
      run,
      take_queued,
   };

   #[test]
   fn the_anchor_sits_at_the_rows_top_right() {
      let [x, y, width, height] = anchor([300.0, 500.0, 900.0, 64.0]);
      assert!((x - 1156.0).abs() < f32::EPSILON);
      assert!((y - 500.0).abs() < f32::EPSILON);
      assert!((width - BUTTON).abs() < f32::EPSILON);
      assert!((height - BUTTON).abs() < f32::EPSILON);
   }

   #[test]
   fn a_narrow_row_keeps_the_anchor_inside_it() {
      let [x, ..] = anchor([300.0, 500.0, 20.0, 64.0]);
      assert!((x - 300.0).abs() < f32::EPSILON);
   }

   #[test]
   fn edit_and_reply_run_the_menus_own_commands() {
      assert_eq!(Act::Edit.command(), Some((1, false)));
      assert_eq!(Act::Reply { ping: true }.command(), Some((0, false)));
      assert_eq!(Act::Reply { ping: false }.command(), Some((0, true)));
      assert_eq!(Act::Pick.command(), None);
   }

   #[test]
   fn an_ignored_edit_is_told_from_an_opened_one() {
      // As seen live: Discord ignores Edit on a forwarded message, and the
      // pane holds its id nowhere, before or after.
      assert_eq!(edit_opened(None, &[], &[]), (false, None));
      assert_eq!(edit_opened(None, &[], &[0x1668]), (true, Some(0x1668)));
      // Open already when e was pressed.
      assert_eq!(edit_opened(None, &[0x1668], &[0x1668]), (true, None));
      assert_eq!(edit_opened(Some(0x1668), &[0x1668], &[0x1668]), (true, Some(0x1668)));
      // Another field held the id all along, and no edit opened.
      assert_eq!(edit_opened(Some(0x1668), &[0x40], &[0x40]), (false, Some(0x1668)));
      // Another field takes the id, and no edit opened: the place stays.
      assert_eq!(edit_opened(Some(0x1668), &[], &[0x40]), (false, Some(0x1668)));
   }

   #[test]
   fn a_panes_words_are_searched_for_the_message() {
      let mut pane = [0u8; 36];
      pane[16..24].copy_from_slice(&77u64.to_ne_bytes());
      assert_eq!(places_of(&pane, 77), [16]);
      assert_eq!(places_of(&pane, 78), [0usize; 0]);
   }

   #[test]
   fn a_stale_message_is_dropped() {
      let at = Instant::now();
      let mut queued = Some(Queued {
         call: 1,
         message: 7,
         act: Act::Pick,
         at,
      });
      assert_eq!(take_queued(&mut queued, at + STALE + Duration::from_millis(1)), None);
      assert_eq!(queued, None);
   }

   #[test]
   fn a_fresh_message_is_taken_once() {
      let at = Instant::now();
      let first = Queued {
         call: 2,
         message: 7,
         act: Act::Pick,
         at,
      };
      let mut queued = Some(first);
      assert_eq!(take_queued(&mut queued, at), Some(first));
      assert_eq!(take_queued(&mut queued, at), None);
   }

   /// One test, as all its parts use the one `CALLS` and `STAGE`.
   #[test]
   fn a_call_fails_only_when_its_act_never_runs() {
      let wait = Duration::from_millis(20);

      let slow = CALLS.fetch_add(1, Ordering::Relaxed) + 1;
      let (taken, was_taken) = mpsc::channel();
      let discord = thread::spawn(move || {
         run(slow, move || {
            taken.send(()).expect("the test waits for this");
            thread::sleep(wait * 10);
            Stage::Settled(Outcome::Done)
         });
      });
      was_taken.recv().expect("the act runs");
      assert!(answer(slow, wait).is_ok(), "the act ran past the wait and opened the picker");
      discord.join().expect("the act ends");

      let untaken = CALLS.fetch_add(1, Ordering::Relaxed) + 1;
      assert!(answer(untaken, wait).is_err());
      let (acted, acts) = mpsc::channel();
      run(untaken, move || {
         acted.send(()).expect("the test holds the other end");
         Stage::Settled(Outcome::Done)
      });
      assert!(acts.try_recv().is_err(), "an act ran for a call that gave up");

      // B192: Discord 2.0.101652 opens the picker after `at_point` returned.
      let late = CALLS.fetch_add(1, Ordering::Relaxed) + 1;
      run(late, || Stage::Opening(7));
      let discord = thread::spawn(move || {
         thread::sleep(wait * 10);
         opened_late(7);
      });
      assert!(answer(late, wait).is_ok(), "the picker opened after at_point returned");
      discord.join().expect("the picker opens");

      // It never opens on the call's message, only on another.
      let never = CALLS.fetch_add(1, Ordering::Relaxed) + 1;
      run(never, || Stage::Opening(7));
      opened_late(8);
      assert!(answer(never, wait).is_err());
   }
}
