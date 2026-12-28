//! Keys a wasm plugin takes by their place on the keyboard, for
//! `ui.add-shortcut-with-repeats` on Linux: with or without a modifier, each
//! repeat told apart from the press, and the keys pressed after one kept back
//! until its handler returned ([`crate::key_order`]). They are taken from the
//! window system's key events ([`crate::shortcuts::linux`]), ahead of
//! [`crate::shortcuts`], whose keys GPUI names by what they type.
//!
//! Discord's UI thread only checks the pressed key against what plugins
//! registered and hands a match to a worker, which runs the handlers, so the
//! window never waits for the plugin engine.

use std::{
   sync::{
      Arc,
      Mutex,
      OnceLock,
      PoisonError,
      mpsc,
   },
   time::Instant,
};

use phoenix_ui_desktop::Shortcut;

use crate::key_order::{
   LIMIT,
   Running,
};

/// The keys plugins registered, each with how many handlers hold it.
pub static KEYS: Mutex<Vec<(Shortcut, usize)>> = Mutex::new(Vec::new());
static WORKER: OnceLock<mpsc::Sender<Taken>> = OnceLock::new();

/// A shortcut taken from Discord, for the worker.
struct Taken {
   shortcut: Shortcut,
   /// Whether it is a key repeat of a key still held, not a press.
   repeat:   bool,
   /// The repeat ends first: once nothing runs, the next may come.
   running:  (Option<Repeat>, Running),
}

/// When the [`Repeat`] under way started.
static REPEATING: Mutex<Option<Instant>> = Mutex::new(None);

/// A key repeat handed to the plugins, until dropped with its [`Running`].
/// Only one is under way at a time: on a busy machine they came faster than
/// the plugin got to run, up to six waited in line, and the ones still
/// waiting ran after the key was let go (task B190). One a plugin hangs on
/// counts no longer than [`LIMIT`].
struct Repeat(Instant);

impl Repeat {
   /// None while the repeat before is still under way.
   fn start() -> Option<Self> {
      let mut repeating = REPEATING.lock().unwrap_or_else(PoisonError::into_inner);
      if repeating.is_some_and(|since| since.elapsed() < LIMIT) {
         return None;
      }
      let now = Instant::now();
      *repeating = Some(now);
      drop(repeating);
      Some(Self(now))
   }
}

impl Drop for Repeat {
   fn drop(&mut self) {
      let mut repeating = REPEATING.lock().unwrap_or_else(PoisonError::into_inner);
      if *repeating == Some(self.0) {
         *repeating = None;
      }
   }
}

/// The wasm plugins' shortcuts by their ids.
static WASM: Mutex<Vec<(u64, Shortcut)>> = Mutex::new(Vec::new());
/// Stands in for a plugin in tests: the worker runs it for each press, with
/// whether it is a key repeat.
#[cfg(test)]
pub static TEST_PLUGIN: Mutex<Option<fn(Shortcut, bool)>> = Mutex::new(None);

/// Holds `shortcut` for wasm shortcut `id`.
pub fn hold_wasm(id: u64, shortcut: Shortcut) {
   hold(shortcut);
   WASM.lock().unwrap_or_else(PoisonError::into_inner).push((id, shortcut));
}

/// Lets wasm shortcut `id` go.
pub fn release_wasm(id: u64) {
   let mut wasm = WASM.lock().unwrap_or_else(PoisonError::into_inner);
   let Some(at) = wasm.iter().position(|(held, _)| *held == id) else {
      return;
   };
   let (_, shortcut) = wasm.remove(at);
   drop(wasm);
   release(shortcut);
}

/// Starts taking `shortcut` from Discord, until the matching [`release`].
pub fn hold(shortcut: Shortcut) {
   let mut keys = KEYS.lock().unwrap_or_else(PoisonError::into_inner);
   match keys.iter_mut().find(|(key, _)| *key == shortcut) {
      Some((_, holders)) => *holders += 1,
      None => keys.push((shortcut, 1)),
   }
}

/// Leaves `shortcut` to Discord again once no handler holds it.
pub fn release(shortcut: Shortcut) {
   let mut keys = KEYS.lock().unwrap_or_else(PoisonError::into_inner);
   if let Some((_, holders)) = keys.iter_mut().find(|(key, _)| *key == shortcut) {
      *holders = holders.saturating_sub(1);
   }
   keys.retain(|&(_, holders)| holders > 0);
}

/// On Discord's UI thread: whether a plugin holds `shortcut`, queueing its
/// handlers when one does. `repeat` when it is a key repeat of a held key: one
/// that comes while the last is still under way is taken and dropped.
pub fn take(shortcut: Shortcut, repeat: bool) -> bool {
   // The settings' shortcut recorder hears it from GPUI.
   if (shortcut.ctrl || shortcut.alt) && crate::shortcuts::recording() {
      return false;
   }
   let held = KEYS
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .iter()
      .any(|&(key, _)| key == shortcut);
   if !held {
      return false;
   }
   let under_way = if repeat {
      let Some(repeat) = Repeat::start() else {
         return true;
      };
      Some(repeat)
   } else {
      None
   };
   worker()
      .send(Taken {
         shortcut,
         repeat,
         running: (under_way, Running::start()),
      })
      .is_ok()
}

fn worker() -> &'static mpsc::Sender<Taken> {
   WORKER.get_or_init(|| {
      let (tx, rx) = mpsc::channel::<Taken>();
      let _ = std::thread::Builder::new()
         .name("sunbird-keys".to_owned())
         .spawn(move || {
            while let Ok(Taken {
               shortcut,
               repeat,
               running,
            }) = rx.recv()
            {
               // Each plugin keeps the press running until its handler returned.
               let running = Arc::new(running);
               #[cfg(test)]
               {
                  let plugin = *TEST_PLUGIN.lock().unwrap_or_else(PoisonError::into_inner);
                  if let Some(plugin) = plugin {
                     plugin(shortcut, repeat);
                  }
               }
               let ids = WASM
                  .lock()
                  .unwrap_or_else(PoisonError::into_inner)
                  .iter()
                  .filter(|(_, held)| *held == shortcut)
                  .map(|(id, _)| *id)
                  .collect::<Vec<_>>();
               for id in ids {
                  phoenix_runtime::wasm_shortcut_pressed(id, repeat, Arc::clone(&running));
               }
            }
         });
      tx
   })
}
