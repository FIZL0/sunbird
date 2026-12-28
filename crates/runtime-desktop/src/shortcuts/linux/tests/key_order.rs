//! Task B133: keys typed right around a mode change. A plugin like vimcord
//! changes the keys it holds only once a press reached it, so the keys typed
//! meanwhile wait for it, in order.

use std::time::{
   Duration,
   Instant,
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
const ESCAPE_KEY: Shortcut = plain(KeySpec::ESCAPE);
/// What [`modal`] holds in NORMAL; in INSERT only Escape.
const NORMAL: [Shortcut; 4] = [plain(b'I'), plain(b'H'), plain(b'J'), SHIFT_H];

/// The presses [`modal`] got.
static GOT: Mutex<Vec<Shortcut>> = Mutex::new(Vec::new());
static HANGS: AtomicBool = AtomicBool::new(false);

/// A plugin with vimcord's modes: `i` goes to INSERT, Escape back to NORMAL
/// and `j` sends Down. It takes a while over each press, as one that crosses
/// a worker, the executor and a wasm call does.
fn modal(shortcut: Shortcut, _repeat: bool) {
   std::thread::sleep(Duration::from_millis(30));
   GOT.lock().unwrap_or_else(PoisonError::into_inner).push(shortcut);
   if shortcut == plain(b'I') {
      NORMAL.into_iter().for_each(crate::physical_keys::release);
      crate::physical_keys::hold(ESCAPE_KEY);
   } else if shortcut == ESCAPE_KEY {
      crate::physical_keys::release(ESCAPE_KEY);
      NORMAL.into_iter().for_each(crate::physical_keys::hold);
   } else if shortcut == plain(b'J') {
      assert_eq!(sent("Down", false, false, false), "Ok(())");
   }
}

/// A plugin that hangs on a press until the test clears [`HANGS`].
fn stuck(_shortcut: Shortcut, _repeat: bool) {
   while HANGS.load(Ordering::Acquire) {
      std::thread::sleep(Duration::from_millis(1));
   }
}

fn got() -> Vec<Shortcut> {
   GOT.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Runs `plugin` for each press, with `held` held until the end of the test.
struct Plugin;

impl Plugin {
   fn start(plugin: fn(Shortcut, bool), held: &[Shortcut]) -> Self {
      GOT.lock().unwrap_or_else(PoisonError::into_inner).clear();
      crate::physical_keys::KEYS
         .lock()
         .unwrap_or_else(PoisonError::into_inner)
         .clear();
      for &shortcut in held {
         crate::physical_keys::hold(shortcut);
      }
      *crate::physical_keys::TEST_PLUGIN
         .lock()
         .unwrap_or_else(PoisonError::into_inner) = Some(plugin);
      Self
   }
}

impl Drop for Plugin {
   /// Waits out the presses still under way, which else change the next
   /// test's keys.
   fn drop(&mut self) {
      HANGS.store(false, Ordering::Release);
      wait_for_plugins();
      *crate::physical_keys::TEST_PLUGIN
         .lock()
         .unwrap_or_else(PoisonError::into_inner) = None;
      crate::physical_keys::KEYS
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
      Self::arrive(&[
         (4, [1, 0, 0, 0, 0]),
         (3, [1, 1, LEFT_SHIFT, 1, 0]),
         (3, [1, 2, LEFT_SHIFT, 0, 0]),
      ]);
      DISPATCHED.lock().unwrap().clear();
      Self { wakes: 0 }
   }

   /// The events of one read of the socket, all dispatched at once.
   fn arrive(events: &[(u32, [u32; 5])]) {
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

/// The events GPUI got: a key's code and state, 0 and the modifiers held, or
/// 0 and 0 for its leave.
fn typed() -> Vec<(u32, u32)> {
   DISPATCHED
      .lock()
      .unwrap()
      .iter()
      .map(|(opcode, _, words)| {
         if *opcode == 3 {
            (words[2], words[3])
         } else {
            (0, words.get(1).copied().unwrap_or(0))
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
   Loop::arrive(&[press(I), press(H), lift(I), lift(H)]);
   gpui.run_until(|| typed().len() >= 2);
   assert_eq!(typed(), [(H, 1), (H, 0)], "h reaches Discord, i does not");
   assert_eq!(got(), [plain(b'I')], "h is not the plugin's in INSERT");
}

#[test]
fn a_command_right_after_escape_types_nothing() {
   let _hooks = hooks();
   let mut gpui = Loop::start();
   let _plugin = Plugin::start(modal, &[ESCAPE_KEY]);
   Loop::arrive(&[press(ESCAPE), press(J), lift(ESCAPE), lift(J)]);
   gpui.run_until(|| typed().len() >= 2);
   assert_eq!(got(), [ESCAPE_KEY, plain(b'J')], "j is the plugin's in NORMAL");
   assert_eq!(typed(), [(DOWN, 1), (DOWN, 0)], "only the Down j sends, no j");
}

#[test]
fn a_burst_through_both_modes_keeps_its_order_and_shift() {
   let _hooks = hooks();
   let mut gpui = Loop::start();
   let _plugin = Plugin::start(modal, &NORMAL);
   // i H h Escape j i h, all in one read of the socket.
   Loop::arrive(&[
      press(I),
      lift(I),
      press(LEFT_SHIFT),
      (4, [1, SHIFT, 0, 0, 0]),
      press(H),
      lift(H),
      lift(LEFT_SHIFT),
      (4, [1, 0, 0, 0, 0]),
      press(H),
      lift(H),
      press(ESCAPE),
      lift(ESCAPE),
      press(J),
      lift(J),
      press(I),
      lift(I),
      press(H),
      lift(H),
   ]);
   // Shift itself went at once: nothing waited before it but h's press.
   gpui.run_until(|| typed().len() >= 12);
   assert_eq!(
      typed(),
      [
         (LEFT_SHIFT, 1),
         (0, SHIFT),
         (H, 1),
         (H, 0),
         (LEFT_SHIFT, 0),
         (0, 0),
         (H, 1),
         (H, 0),
         (DOWN, 1),
         (DOWN, 0),
         (H, 1),
         (H, 0),
      ],
      "each key in its mode, Shift around the first H only"
   );
   assert_eq!(got(), [plain(b'I'), ESCAPE_KEY, plain(b'J'), plain(b'I')]);
}

/// `h` and `j` still down behind Escape: `h`'s repeat, which would come
/// faster than the plugin handles it, must not run ahead of `j`.
#[test]
fn a_waiting_key_is_not_overtaken_by_the_repeat_of_the_one_before() {
   let _hooks = hooks();
   let mut gpui = Loop::start();
   let _plugin = Plugin::start(modal, &[ESCAPE_KEY]);
   REPEAT_RATE.store(200, Ordering::Relaxed);
   REPEAT_DELAY.store(1, Ordering::Relaxed);
   Loop::arrive(&[press(ESCAPE), lift(ESCAPE), press(H), press(J)]);
   gpui.run_until(|| got().len() >= 3);
   Loop::arrive(&[lift(H), lift(J)]);
   REPEAT_RATE.store(25, Ordering::Relaxed);
   REPEAT_DELAY.store(600, Ordering::Relaxed);
   assert_eq!(got()[..3], [ESCAPE_KEY, plain(b'H'), plain(b'J')]);
}

#[test]
fn a_plugin_that_hangs_gives_the_keys_back() {
   let _hooks = hooks();
   let mut gpui = Loop::start();
   HANGS.store(true, Ordering::Release);
   let _plugin = Plugin::start(stuck, &[plain(b'I')]);
   Loop::arrive(&[press(I), press(H), lift(I), lift(H)]);
   assert!(typed().is_empty(), "h waits for the plugin");
   gpui.run_until(|| typed().len() >= 2);
   assert_eq!(typed(), [(H, 1), (H, 0)], "the plugin still hangs");
   // The hung press no longer counts.
   DISPATCHED.lock().unwrap().clear();
   Loop::arrive(&[press(H), lift(H)]);
   assert_eq!(typed(), [(H, 1), (H, 0)]);
}

#[test]
fn keys_typed_before_focus_leaves_do_not_wait_for_it_back() {
   let _hooks = hooks();
   let mut gpui = Loop::start();
   let _plugin = Plugin::start(modal, &[plain(b'I')]);
   Loop::arrive(&[press(I), press(H), (2, [2, 0, 0, 0, 0])]);
   assert_eq!(typed(), [(H, 1), (0, 0)], "h, then the leave");
   assert!(WAYLAND_WAITING.lock().unwrap().is_empty());
   gpui.run_until(|| !got().is_empty());
}

/// Audit A7: `j` and `k` typed so that `k` is down before `j` is up.
#[test]
fn letting_go_of_a_taken_key_after_the_next_one_goes_with_it() {
   let _hooks = hooks();
   crate::physical_keys::hold(plain(b'J'));
   crate::physical_keys::hold(PLAIN_K);
   assert!(filter(J, true, 0));
   assert!(filter(K, true, 0));
   assert!(filter(J, false, 0), "GPUI never saw j pressed");
   assert!(filter(K, false, 0));
   crate::physical_keys::release(plain(b'J'));
   crate::physical_keys::release(PLAIN_K);
}

fn xcb_event(kind: u8, code: u32) -> [u8; 32] {
   let mut event = [0; 32];
   event[0] = kind;
   event[1] = u8::try_from(code + 8).unwrap();
   event
}

/// Polls as GPUI's X11 loop does, until nothing is left: each event's kind
/// and evdev code.
fn x11_poll() -> Vec<(u8, u32)> {
   let mut polled = Vec::new();
   loop {
      // SAFETY: the fake libxcb takes any connection.
      let event = unsafe { poll_detour(addr(&CONNECTION_OBJ)) };
      if event.is_null() {
         return polled;
      }
      // SAFETY: a 32-byte event the hook handed out, freed after.
      unsafe {
         polled.push((*event, u32::from(*event.add(1)) - 8));
         libc::free(event.cast());
      }
   }
}

#[test]
fn x11_keys_wait_too_and_focus_out_forgets_taken_keys() {
   const FOCUS_OUT: u8 = 10;
   let _hooks = hooks();
   fake_xcb();
   // The hook takes the connection a key comes in on for GPUI's.
   XCB_QUEUE.lock().unwrap().extend([xcb_event(2, K), xcb_event(3, K)]);
   assert_eq!(x11_poll(), [(2, K), (3, K)]);
   let _plugin = Plugin::start(modal, &NORMAL);
   XCB_QUEUE.lock().unwrap().extend([
      xcb_event(2, I),
      xcb_event(2, H),
      xcb_event(3, I),
      xcb_event(3, H),
   ]);
   let mut polled = x11_poll();
   let deadline = Instant::now() + Duration::from_secs(6);
   while polled.len() < 2 && Instant::now() < deadline {
      // GPUI polls again once woken.
      if X11_WAKES.swap(0, Ordering::AcqRel) > 0 {
         polled.extend(x11_poll());
      }
      std::thread::sleep(Duration::from_millis(1));
   }
   assert_eq!(polled, [(2, H), (3, H)]);
   assert_eq!(got(), [plain(b'I')]);

   // Escape taken, then focus goes before its release: the next press of it
   // is no repeat.
   XCB_QUEUE.lock().unwrap().push_back(xcb_event(2, ESCAPE));
   assert_eq!(x11_poll(), []);
   assert!(HELD.contains(ESCAPE));
   XCB_QUEUE.lock().unwrap().push_back(xcb_event(FOCUS_OUT, 0));
   assert_eq!(x11_poll(), [(FOCUS_OUT, 0)]);
   assert!(!HELD.contains(ESCAPE));
}

/// A plugin that notes each press, then hangs until the test clears [`HANGS`].
fn slow(shortcut: Shortcut, repeat: bool) {
   GOT.lock().unwrap_or_else(PoisonError::into_inner).push(shortcut);
   stuck(shortcut, repeat);
}

/// Task B190: on a busy machine a held key's repeats came faster than
/// vimcord got to run, waited in line, and moved its cursor on after the key
/// was let go.
#[test]
fn repeats_the_plugin_is_behind_on_do_not_run_after_the_release() {
   let _hooks = hooks();
   let _gpui = Loop::start();
   HANGS.store(true, Ordering::Release);
   let _plugin = Plugin::start(slow, &[plain(b'J')]);
   REPEAT_RATE.store(100, Ordering::Relaxed);
   REPEAT_DELAY.store(1, Ordering::Relaxed);
   Loop::arrive(&[press(J)]);
   let deadline = Instant::now() + Duration::from_secs(6);
   // The press and five repeats, all fired while the plugin hangs on the press.
   while FIRED.lock().unwrap_or_else(PoisonError::into_inner).len() < 6 && Instant::now() < deadline {
      std::thread::sleep(Duration::from_millis(1));
   }
   Loop::arrive(&[lift(J)]);
   REPEAT_RATE.store(25, Ordering::Relaxed);
   REPEAT_DELAY.store(600, Ordering::Relaxed);
   HANGS.store(false, Ordering::Release);
   wait_for_plugins();
   assert_eq!(got(), [plain(b'J'); 2], "the press and one repeat at most");
}

/// Each key [`marks`] got, and whether it was a repeat.
static MARKED: Mutex<Vec<(Shortcut, bool)>> = Mutex::new(Vec::new());

fn marks(shortcut: Shortcut, repeat: bool) {
   MARKED
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .push((shortcut, repeat));
}

fn marked() -> Vec<(Shortcut, bool)> {
   MARKED.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Task B135: `p` held a moment too long pinned a message again and again, as
/// a repeat reached the plugin as one more press.
#[test]
fn a_held_keys_repeats_reach_the_plugin_marked() {
   const P: u32 = 25;
   let _hooks = hooks();
   let mut gpui = Loop::start();
   MARKED.lock().unwrap_or_else(PoisonError::into_inner).clear();
   let _plugin = Plugin::start(marks, &[plain(b'P')]);
   REPEAT_RATE.store(100, Ordering::Relaxed);
   REPEAT_DELAY.store(20, Ordering::Relaxed);
   Loop::arrive(&[press(P)]);
   gpui.run_until(|| marked().len() >= 3);
   // One that comes while the one before still runs is dropped.
   wait_for_plugins();
   // The compositor's own repeat (wl_keyboard 10, state 2).
   Loop::arrive(&[(3, [1, 20, P, 2, 0])]);
   Loop::arrive(&[lift(P)]);
   wait_for_plugins();
   let held = marked();
   assert!(held.len() >= 4, "{held:?}");
   assert_eq!(held[0], (plain(b'P'), false), "the press");
   assert!(held[1..].iter().all(|&key| key == (plain(b'P'), true)), "its repeats: {held:?}");
   // Let go and pressed again: a press, however soon.
   REPEAT_DELAY.store(600, Ordering::Relaxed);
   Loop::arrive(&[press(P), lift(P)]);
   wait_for_plugins();
   REPEAT_RATE.store(25, Ordering::Relaxed);
   assert_eq!(marked()[held.len()..], [(plain(b'P'), false)], "a second tap");
   assert_eq!(typed(), [], "Discord sees none of it");
}

#[test]
fn x11_repeats_reach_the_plugin_marked() {
   let _hooks = hooks();
   MARKED.lock().unwrap_or_else(PoisonError::into_inner).clear();
   let _plugin = Plugin::start(marks, &[PLAIN_K]);
   for pressed in [true, true, false, true] {
      assert!(filter(K, pressed, 0));
   }
   assert!(filter(K, false, 0));
   wait_for_plugins();
   assert_eq!(marked(), [(PLAIN_K, false), (PLAIN_K, true), (PLAIN_K, false)]);
}
