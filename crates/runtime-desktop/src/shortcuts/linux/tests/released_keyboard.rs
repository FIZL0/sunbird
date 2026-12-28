//! Task B202: GPUI makes a new `wl_keyboard` and releases the one before when
//! the seat's keyboards or pointers change. A key sent in between waits for
//! the new one: handed to the released one, it crashed Discord.

use super::*;

const A: u32 = 30;
const DOWN: u32 = 108;

/// GPUI's next `wl_keyboard`.
static NEXT_PROXY: u8 = 0;

/// GPUI releases its `wl_keyboard` for a new one, which had no event yet.
fn replace_keyboard() {
   GPUI_KEYBOARD.store(addr(&NEXT_PROXY), Ordering::Release);
   // SAFETY: the fake `wl_proxy_destroy` takes any proxy.
   unsafe { proxy_destroy_detour(addr(&PROXY_OBJ)) };
}

/// Queues `wl_keyboard` event `opcode` on GPUI's queue.
fn queue_event(opcode: u32, message: &'static u8, words: &[u32]) {
   GPUI_EVENTS.lock().unwrap().push_back((
      opcode,
      ptr::from_ref(message) as usize,
      words.to_vec(),
   ));
}

/// What GPUI's dispatcher got since the last call: opcode and words.
fn dispatched() -> Vec<(u32, Vec<u32>)> {
   std::mem::take(&mut *DISPATCHED.lock().unwrap())
      .into_iter()
      .map(|(opcode, _, words)| (opcode, words))
      .collect()
}

#[test]
fn a_sent_key_waits_for_the_keyboard_after_a_released_one() {
   let _hooks = hooks();
   fake_wayland();
   let display = addr(&DISPLAY_OBJ);
   queue_event(4, &MODIFIERS_MSG, &[6, 0, 0, 0, 0]);
   queue_event(3, &KEY_MSG, &[7, 1000, A, 1]);
   queue_event(3, &KEY_MSG, &[7, 1010, A, 0]);
   assert_eq!(backend_dispatch(display), 3);
   assert_eq!(dispatched().len(), 3);

   // One sent just before the release and one just after it.
   assert_eq!(sent("Down", false, false, false), "Ok(())");
   replace_keyboard();
   assert_eq!(sent("Down", false, false, false), "Ok(())", "between two keyboards");
   assert_eq!(backend_dispatch(display), 0, "nothing goes to the released one");
   assert_eq!(dispatched(), []);

   // The new keyboard's first event wakes GPUI for them.
   let wakes = WAYLAND_WAKES.load(Ordering::Relaxed);
   queue_event(1, &ENTER_MSG, &[8]);
   assert_eq!(backend_dispatch(display), 1);
   assert_eq!(dispatched(), [(1, vec![8])]);
   assert_eq!(WAYLAND_WAKES.load(Ordering::Relaxed), wakes + 1);
   assert_eq!(backend_dispatch(display), 4);
   let press = (3, vec![8, 1010, DOWN, 1]);
   let release = (3, vec![8, 1010, DOWN, 0]);
   assert_eq!(dispatched(), [press.clone(), release.clone(), press, release]);
   assert_eq!(backend_dispatch(display), 0, "sent once");
}

#[test]
fn another_object_destroyed_keeps_the_keyboard() {
   let _hooks = hooks();
   fake_wayland();
   let display = addr(&DISPLAY_OBJ);
   queue_event(4, &MODIFIERS_MSG, &[6, 0, 0, 0, 0]);
   queue_event(3, &KEY_MSG, &[7, 1000, A, 0]);
   assert_eq!(backend_dispatch(display), 2);
   dispatched();
   // SAFETY: the fake `wl_proxy_destroy` takes any proxy.
   unsafe { proxy_destroy_detour(addr(&CALLBACK)) };
   assert_eq!(sent("Down", false, false, false), "Ok(())");
   assert_eq!(backend_dispatch(display), 2);
   assert_eq!(dispatched().len(), 2);
}

#[test]
fn a_waiting_real_event_waits_for_the_next_keyboard_too() {
   let _hooks = hooks();
   fake_wayland();
   let display = addr(&DISPLAY_OBJ);
   queue_event(1, &ENTER_MSG, &[5]);
   assert_eq!(backend_dispatch(display), 1);
   dispatched();
   WAYLAND_WAITING.lock().unwrap().push(
      Kind::Rest,
      (4, ptr::from_ref(&MODIFIERS_MSG) as usize, [6, 0, 0, 0, 0]),
   );
   replace_keyboard();
   assert_eq!(backend_dispatch(display), 0);
   assert_eq!(dispatched(), []);
   queue_event(1, &ENTER_MSG, &[8]);
   assert_eq!(backend_dispatch(display), 1);
   assert_eq!(backend_dispatch(display), 1);
   assert_eq!(dispatched(), [(1, vec![8]), (4, vec![6, 0, 0, 0, 0])]);
}

#[test]
fn a_sent_key_is_dropped_when_no_keyboard_comes_for_long() {
   let _hooks = hooks();
   fake_wayland();
   let display = addr(&DISPLAY_OBJ);
   queue_event(4, &MODIFIERS_MSG, &[6, 0, 0, 0, 0]);
   queue_event(3, &KEY_MSG, &[7, 1000, A, 0]);
   assert_eq!(backend_dispatch(display), 2);
   dispatched();
   replace_keyboard();
   assert_eq!(sent("Down", false, false, false), "Ok(())");
   *KEYBOARD_RELEASED.lock().unwrap() =
      Instant::now().checked_sub(KEYBOARD_GAP + Duration::from_secs(1));
   queue_event(1, &ENTER_MSG, &[8]);
   assert_eq!(backend_dispatch(display), 1);
   assert_eq!(backend_dispatch(display), 0);
   assert_eq!(dispatched(), [(1, vec![8])]);
}
