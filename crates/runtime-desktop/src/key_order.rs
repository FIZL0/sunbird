//! Keeps keys in order around a press a plugin took. A plugin with modes
//! changes the keys it holds only while it handles a press, on another
//! thread, so whether the keys typed meanwhile are its own or Discord's is
//! known only once it is done. Until then they wait, in order (task B133).

use std::sync::{
   Mutex,
   MutexGuard,
   PoisonError,
};
#[cfg(target_os = "linux")]
use std::{
   collections::VecDeque,
   sync::{
      Condvar,
      OnceLock,
      atomic::{
         AtomicBool,
         AtomicU64,
         Ordering,
      },
   },
   time::Duration,
};

/// How long keys wait for the plugin: longer than one `ui.focus-list` (1.5 s),
/// but a plugin that hangs, or tries several times, must not keep the
/// keyboard. Keys past it go by the shortcuts held then.
#[cfg(target_os = "linux")]
pub const LIMIT: Duration = Duration::from_secs(2);

struct State {
   /// Taken presses no plugin is done with yet.
   running: usize,
   /// Goes up when [`LIMIT`] passes: presses from before no longer count.
   given_up: u64,
   /// Whether keys wait for `running` to reach 0.
   #[cfg(target_os = "linux")]
   waiting: bool,
   /// Whether the keys waiting now go without waiting any longer.
   #[cfg(target_os = "linux")]
   let_go:  bool,
}

static STATE: Mutex<State> = Mutex::new(State {
   running: 0,
   given_up: 0,
   #[cfg(target_os = "linux")]
   waiting: false,
   #[cfg(target_os = "linux")]
   let_go: false,
});
#[cfg(target_os = "linux")]
static CHANGED: Condvar = Condvar::new();

fn state() -> MutexGuard<'static, State> {
   STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A press a plugin took, until dropped: once its handlers returned, or will
/// never run.
pub struct Running {
   given_up: u64,
}

impl Running {
   pub fn start() -> Self {
      let mut state = state();
      state.running += 1;
      Self {
         given_up: state.given_up,
      }
   }
}

impl Drop for Running {
   fn drop(&mut self) {
      let mut state = state();
      if state.given_up == self.given_up {
         state.running = state.running.saturating_sub(1);
      }
      drop(state);
      #[cfg(target_os = "linux")]
      CHANGED.notify_all();
   }
}

/// Whether a key pressed now waits: for a plugin to be done with an earlier
/// press, or for the keys it `sent` to reach Discord.
#[cfg(target_os = "linux")]
pub fn busy(sent: &AtomicBool) -> bool {
   let state = state();
   // `sent` second: a plugin sends its keys before it is done.
   (state.running > 0 || sent.load(Ordering::Acquire)) && !state.let_go
}

/// Lets the keys waiting now go without waiting any longer, until
/// [`none_wait`].
#[cfg(target_os = "linux")]
pub fn let_go() {
   state().let_go = true;
}

/// Says no key waits any more.
#[cfg(target_os = "linux")]
pub fn none_wait() {
   let mut state = state();
   state.let_go = false;
   state.waiting = false;
   drop(state);
   CHANGED.notify_all();
}

/// Calls `wake` from another thread once no press is running, or after
/// [`LIMIT`]. False when there is no such thread, so nothing may wait.
#[cfg(target_os = "linux")]
pub fn wake_when_done(wake: fn()) -> bool {
   static WATCHER: OnceLock<bool> = OnceLock::new();
   let watched = *WATCHER.get_or_init(|| {
      std::thread::Builder::new()
         .name("sunbird-key-order".to_owned())
         .spawn(move || watch(wake))
         .inspect_err(|err| log::warn!("shortcuts: keys keep no order: {err}"))
         .is_ok()
   });
   state().waiting = watched;
   CHANGED.notify_all();
   watched
}

#[cfg(target_os = "linux")]
fn watch(wake: fn()) {
   loop {
      let mut state = CHANGED
         .wait_while(state(), |state| !state.waiting)
         .unwrap_or_else(PoisonError::into_inner);
      state = CHANGED
         .wait_timeout_while(state, LIMIT, |state| state.waiting && state.running > 0)
         .unwrap_or_else(PoisonError::into_inner)
         .0;
      let still_wait = std::mem::take(&mut state.waiting);
      let gave_up = still_wait && state.running > 0;
      if gave_up {
         state.running = 0;
         state.given_up += 1;
         state.let_go = true;
      }
      drop(state);
      if gave_up {
         log::warn!("shortcuts: a plugin still handles a key after {LIMIT:?}, the next keys go on");
      }
      if still_wait {
         wake();
      }
   }
}

/// What an event that may wait is.
#[cfg(target_os = "linux")]
#[derive(Clone, Copy)]
pub enum Kind {
   /// A key by its evdev code.
   Press(u32),
   Release(u32),
   /// A modifier, or anything else that only has to keep its place.
   Rest,
}

/// The events waiting, oldest first.
#[cfg(target_os = "linux")]
pub struct Waiting<E>(VecDeque<(Kind, E)>);

#[cfg(target_os = "linux")]
impl<E> Waiting<E> {
   pub const fn new() -> Self {
      Self(VecDeque::new())
   }

   pub fn is_empty(&self) -> bool {
      self.0.is_empty()
   }

   /// Whether a key pressed after those handed on waits.
   pub fn has_press(&self) -> bool {
      self.0.iter().any(|(kind, _)| matches!(kind, Kind::Press(_)))
   }

   /// Whether an event of `kind` behind the first `earlier` ones waits. A
   /// release waits only behind its own press, so letting go of a key a
   /// plugin took stops its repeat at once.
   fn waits(&self, earlier: usize, kind: Kind, busy: bool) -> bool {
      match kind {
         Kind::Press(_) => busy || earlier > 0,
         Kind::Rest => earlier > 0,
         Kind::Release(code) => {
            self
               .0
               .iter()
               .take(earlier)
               .any(|(kind, _)| matches!(kind, Kind::Press(pressed) if *pressed == code))
         },
      }
   }

   /// Whether an event of `kind` arriving now has to wait.
   pub fn next_waits(&self, kind: Kind, busy: bool) -> bool {
      self.waits(self.0.len(), kind, busy)
   }

   pub fn push(&mut self, kind: Kind, event: E) {
      self.0.push_back((kind, event));
   }

   /// The oldest event that need not wait.
   pub fn pop(&mut self, busy: bool) -> Option<E> {
      let at = (0..self.0.len()).find(|&at| !self.waits(at, self.0[at].0, busy))?;
      self.0.remove(at).map(|(_, event)| event)
   }
}

/// The evdev codes of taken keys still held down. More than one at once: the
/// next key is often down before the last is up.
#[cfg(target_os = "linux")]
pub struct Codes([AtomicU64; 4]);

#[cfg(target_os = "linux")]
impl Codes {
   pub const fn new() -> Self {
      Self([const { AtomicU64::new(0) }; 4])
   }

   /// `code`'s word and bit; none past the keyboard's keys, which no
   /// shortcut names.
   fn bit(&self, code: u32) -> Option<(&AtomicU64, u64)> {
      let word = self.0.get(usize::try_from(code / 64).ok()?)?;
      Some((word, 1 << (code % 64)))
   }

   pub fn contains(&self, code: u32) -> bool {
      self
         .bit(code)
         .is_some_and(|(word, bit)| word.load(Ordering::Relaxed) & bit != 0)
   }

   pub fn insert(&self, code: u32) {
      if let Some((word, bit)) = self.bit(code) {
         word.fetch_or(bit, Ordering::Relaxed);
      }
   }

   /// Whether `code` was there.
   pub fn remove(&self, code: u32) -> bool {
      self
         .bit(code)
         .is_some_and(|(word, bit)| word.fetch_and(!bit, Ordering::Relaxed) & bit != 0)
   }

   pub fn clear(&self) {
      for word in &self.0 {
         word.store(0, Ordering::Relaxed);
      }
   }
}
