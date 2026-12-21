//! Task B133: keys typed right around a mode change. A plugin like vimcord
//! changes the keys it holds only once a press reached it, so the keys typed
//! meanwhile wait for it, in order.

use std::{
   sync::atomic::AtomicU32,
   time::{
      Duration,
      Instant,
   },
};

use super::*;

const ESCAPE: u32 = 1;
const I: u32 = 23;
const H: u32 = 35;
const J: u32 = 36;
const LEFT_SHIFT: u32 = 42;
const DOWN: u32 = 108;

const fn plain(key: u8) -> Shortcut {
   Shortcut {
      key,
      ctrl: false,
      shift: false,
      alt: false,
   }
}

const SHIFT_H: Shortcut = Shortcut {
   shift: true,
   ..plain(b'H')
};
const ESCAPE_KEY: Shortcut = plain(ShortcutSpec::ESCAPE);
/// What [`modal`] holds in NORMAL; in INSERT only Escape.
const NORMAL: [Shortcut; 4] = [plain(b'I'), plain(b'H'), plain(b'J'), SHIFT_H];

/// The presses [`modal`] and [`stuck`] got.
static GOT: Mutex<Vec<Shortcut>> = Mutex::new(Vec::new());
/// How long [`stuck`] takes over a press, in ms.
static STUCK_MS: AtomicU32 = AtomicU32::new(0);

/// A plugin with vimcord's modes: `i` goes to INSERT, Escape back to NORMAL
/// and `j` sends Down. It takes a while over each press, as one that crosses
/// a worker, the executor and a wasm call does.
fn modal(shortcut: Shortcut) {
   std::thread::sleep(Duration::from_millis(30));
   GOT.lock().unwrap_or_else(PoisonError::into_inner).push(shortcut);
   if shortcut == plain(b'I') {
      NORMAL.map(crate::shortcuts::release);
      crate::shortcuts::hold(ESCAPE_KEY);
   } else if shortcut == ESCAPE_KEY {
      crate::shortcuts::release(ESCAPE_KEY);
      NORMAL.map(crate::shortcuts::hold);
   } else if shortcut == plain(b'J') {
      assert_eq!(sent("Down", false, false, false), "Ok(())");
   }
}

/// A plugin that hangs on `i` and changes nothing.
fn stuck(shortcut: Shortcut) {
   GOT.lock().unwrap_or_else(PoisonError::into_inner).push(shortcut);
   if shortcut == plain(b'I') {
      let ms = u64::from(STUCK_MS.load(Ordering::Relaxed));
      std::thread::sleep(Duration::from_millis(ms));
   }
}

fn got() -> Vec<Shortcut> {
   GOT.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Runs `plugin` for each press, with `held` held until the end of the test.
struct Plugin;

impl Plugin {
   fn start(plugin: fn(Shortcut), held: &[Shortcut]) -> Self {
      GOT.lock().unwrap_or_else(PoisonError::into_inner).clear();
      crate::shortcuts::KEYS
         .lock()
         .unwrap_or_else(PoisonError::into_inner)
         .clear();
      for &shortcut in held {
         crate::shortcuts::hold(shortcut);
      }
      *crate::shortcuts::TEST_PLUGIN
         .lock()
         .unwrap_or_else(PoisonError::into_inner) = Some(plugin);
      Self
   }
}

impl Drop for Plugin {
   fn drop(&mut self) {
      *crate::shortcuts::TEST_PLUGIN
         .lock()
         .unwrap_or_else(PoisonError::into_inner) = None;
      crate::shortcuts::KEYS
         .lock()
         .unwrap_or_else(PoisonError::into_inner)
         .clear();
      stop_repeat(None);
   }
}

/// GPUI's Wayland loop, which dispatches only when its socket got something.
struct Loop {
   wakes: u32,
}

impl Loop {
   /// A keyboard that saw a modifiers and a key event already, as sent keys
   /// need.
   fn start() -> Self {
      fake_wayland();
      let mut gpui = Self { wakes: 0 };
      gpui.arrive(&[
         (4, [1, 0, 0, 0, 0]),
         (3, [1, 1, LEFT_SHIFT, 1, 0]),
         (3, [1, 2, LEFT_SHIFT, 0, 0]),
      ]);
      DISPATCHED.lock().unwrap().clear();
      gpui
   }

   /// The events of one read of the socket, all dispatched at once.
   fn arrive(&mut self, events: &[(u32, [u32; 5])]) {
      GPUI_EVENTS.lock().unwrap().extend(events.iter().map(|(opcode, words)| {
         let (message, count) = if *opcode == 3 {
            (&KEY_MSG, 4)
         } else {
            (&MODIFIERS_MSG, 5)
         };
         (*opcode, ptr::from_ref(message) as usize, words[..count].to_vec())
      }));
      backend_dispatch(addr(&DISPLAY_OBJ));
   }

   /// Dispatches on each wake until `done`, for 6 s at most.
   fn run_until(&mut self, done: impl Fn() -> bool) {
      let deadline = Instant::now() + Duration::from_secs(6);
      while !done() && Instant::now() < deadline {
         let wakes = WAYLAND_WAKES.load(Ordering::Acquire);
         if wakes == self.wakes {
            std::thread::sleep(Duration::from_millis(1));
         } else {
            self.wakes = wakes;
            backend_dispatch(addr(&DISPLAY_OBJ));
         }
      }
      assert_eq!(OUT_OF_SCOPE.load(Ordering::Relaxed), 0);
   }
}

/// The key and Shift events GPUI got: a key's code and state, or the
/// modifiers held.
fn typed() -> Vec<(u32, u32)> {
   DISPATCHED
      .lock()
      .unwrap()
      .iter()
      .map(|(opcode, _, words)| {
         if *opcode == 3 {
            (words[2], words[3])
         } else {
            (0, words[1])
         }
      })
      .collect()
}

const fn press(code: u32) -> (u32, [u32; 5]) {
   (3, [1, 10, code, 1, 0])
}

const fn lift(code: u32) -> (u32, [u32; 5]) {
   (3, [1, 10, code, 0, 0])
}

#[test]
fn a_letter_right_after_i_is_typed() {
   let _hooks = hooks();
   let mut gpui = Loop::start();
   let _plugin = Plugin::start(modal, &NORMAL);
   gpui.arrive(&[press(I), press(H), lift(I), lift(H)]);
   gpui.run_until(|| typed().len() >= 2);
   assert_eq!(typed(), [(H, 1), (H, 0)], "h reaches Discord, i does not");
   assert_eq!(got(), [plain(b'I')], "h is not the plugin's in INSERT");
}

#[test]
fn a_command_right_after_escape_types_nothing() {
   let _hooks = hooks();
   let mut gpui = Loop::start();
   let _plugin = Plugin::start(modal, &[ESCAPE_KEY]);
   gpui.arrive(&[press(ESCAPE), press(J), lift(ESCAPE), lift(J)]);
   gpui.run_until(|| typed().len() >= 2);
   assert_eq!(got(), [ESCAPE_KEY, plain(b'J')], "j is the plugin's in NORMAL");
   assert_eq!(typed(), [(DOWN, 1), (DOWN, 0)], "only the Down j sends, no j");
}
