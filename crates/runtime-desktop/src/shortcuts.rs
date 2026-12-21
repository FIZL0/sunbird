//! Keyboard shortcuts for `phoenix.ui.addShortcut`. Discord's UI thread only
//! checks the pressed key against what plugins registered and hands a match to
//! a worker, which runs the handlers, so the window never waits for the
//! plugin engine.

use std::sync::{
   Arc,
   Mutex,
   OnceLock,
   PoisonError,
   mpsc,
};

use phoenix_ui_desktop::Shortcut;

use crate::key_order::Running;

/// The keys plugins registered, each with how many handlers hold it.
static KEYS: Mutex<Vec<(Shortcut, usize)>> = Mutex::new(Vec::new());
static WORKER: OnceLock<mpsc::Sender<Taken>> = OnceLock::new();

/// A shortcut taken from Discord, for the worker.
struct Taken {
   shortcut: Shortcut,
   /// Whether it is a key repeat of a key still held, not a press.
   repeat:   bool,
   running:  Running,
}

/// The wasm plugins' shortcuts by their ids.
static WASM: Mutex<Vec<(u64, Shortcut)>> = Mutex::new(Vec::new());
/// Stands in for a plugin in tests: the worker runs it for each press, with
/// whether it is a key repeat.
#[cfg(test)]
static TEST_PLUGIN: Mutex<Option<fn(Shortcut, bool)>> = Mutex::new(None);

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
   phoenix_ui_desktop::set_shortcut_handler(take);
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
/// handlers when one does.
fn take(shortcut: Shortcut) -> bool {
   take_key(shortcut, false)
}

/// [`take`], of a key repeat when `repeat`.
fn take_key(shortcut: Shortcut, repeat: bool) -> bool {
   let held = KEYS
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .iter()
      .any(|&(key, _)| key == shortcut);
   held
      && worker()
         .send(Taken {
            shortcut,
            repeat,
            running: Running::start(),
         })
         .is_ok()
}

fn worker() -> &'static mpsc::Sender<Taken> {
   WORKER.get_or_init(|| {
      let (tx, rx) = mpsc::channel::<Taken>();
      let _ = std::thread::Builder::new()
         .name("sunbird-shortcuts".to_owned())
         .spawn(move || {
            while let Ok(Taken {
               shortcut,
               repeat,
               running,
            }) = rx.recv()
            {
               // Each wasm plugin keeps the press running until its handler
               // returned; the JS ones have by the end of the loop.
               let running = Arc::new(running);
               #[cfg(test)]
               {
                  let plugin = *TEST_PLUGIN.lock().unwrap_or_else(PoisonError::into_inner);
                  if let Some(plugin) = plugin {
                     plugin(shortcut, repeat);
                  }
               }
               if let Some(engine) = phoenix_runtime::engine() {
                  crate::js::ui::run_shortcut(&engine, shortcut);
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

/// Linux GPUI reads keys from libwayland-client and libxcb, both shared
/// libraries, so their event paths are hooked there and need no locator.
/// Keys are matched by evdev code, the physical key, as `X11` key codes are
/// evdev codes plus 8.
#[cfg(target_os = "linux")]
pub mod linux {
   use std::{
      collections::VecDeque,
      ffi::{
         CStr,
         c_char,
         c_int,
         c_uint,
         c_void,
      },
      ptr::{
         self,
         NonNull,
      },
      sync::{
         Condvar,
         Mutex,
         OnceLock,
         PoisonError,
         atomic::{
            AtomicBool,
            AtomicPtr,
            AtomicU32,
            AtomicUsize,
            Ordering,
         },
      },
      time::{
         Duration,
         Instant,
      },
   };

   use phoenix_hook::Inline;
   use phoenix_runtime::{
      SentKey,
      ShortcutSpec,
      UiRefusal,
   };
   use phoenix_ui_desktop::Shortcut;

   use crate::key_order::{
      self,
      Codes,
      Kind,
      Waiting,
   };

   /// libwayland-client's `wl_dispatcher_func_t`, with `union wl_argument`
   /// read as the 8-byte words it is.
   type Dispatcher =
      unsafe extern "C" fn(*const c_void, *mut c_void, u32, *const c_void, *const u64) -> c_int;
   type AddDispatcher =
      unsafe extern "C" fn(*mut c_void, Dispatcher, *const c_void, *mut c_void) -> c_int;
   type GetClass = unsafe extern "C" fn(*mut c_void) -> *const c_char;
   type NextEvent = unsafe extern "C" fn(*mut c_void) -> *mut u8;

   /// The same bits in `X11` key state and in a Wayland keymap's modifier
   /// mask, whose first indices xkbcommon fixes as Shift, Lock, Control and
   /// Mod1 (Alt).
   const SHIFT: u32 = 1 << 0;
   const CONTROL: u32 = 1 << 2;
   const ALT: u32 = 1 << 3;

   static ADD_DISPATCHER: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
   static POLL: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
   static WAIT: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
   static GET_CLASS: OnceLock<GetClass> = OnceLock::new();
   static KEYBOARD: OnceLock<Dispatcher> = OnceLock::new();
   static MODIFIERS: AtomicU32 = AtomicU32::new(0);
   /// The taken keys still held down.
   static HELD: Codes = Codes::new();
   /// The compositor's key repeat from `wl_keyboard.repeat_info`: keys a
   /// second (0 for none) and the delay before the first, in ms.
   static REPEAT_RATE: AtomicU32 = AtomicU32::new(25);
   static REPEAT_DELAY: AtomicU32 = AtomicU32::new(600);
   /// The taken key [`repeater`] repeats on Wayland, if any.
   static REPEAT: Mutex<Option<Repeat>> = Mutex::new(None);
   static REPEAT_WAKE: Condvar = Condvar::new();
   static REPEATER: OnceLock<()> = OnceLock::new();

   /// A held key's repeat: its evdev code, its shortcut, when it next fires
   /// and how often.
   struct Repeat {
      code:     u32,
      shortcut: Shortcut,
      next:     Instant,
      every:    Duration,
   }

   type DispatchQueue = unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int;
   type DispatchPending = unsafe extern "C" fn(*mut c_void) -> c_int;
   type MarshalFlags =
      unsafe extern "C" fn(*mut c_void, u32, *const c_void, u32, u32, ...) -> *mut c_void;
   type ProxyVersion = unsafe extern "C" fn(*mut c_void) -> u32;
   type ProxyDestroy = unsafe extern "C" fn(*mut c_void);
   type DisplayFlush = unsafe extern "C" fn(*mut c_void) -> c_int;
   type GetInputFocus = unsafe extern "C" fn(*mut c_void) -> c_uint;
   type DiscardReply = unsafe extern "C" fn(*mut c_void, c_uint);
   type XcbFlush = unsafe extern "C" fn(*mut c_void) -> c_int;

   type CreateWrapper = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
   type SetQueue = unsafe extern "C" fn(*mut c_void, *mut c_void);

   /// What wakes GPUI's Wayland loop from another thread: a `wl_display.sync`
   /// whose answer makes the socket readable.
   struct WaylandWake {
      marshal:  MarshalFlags,
      callback: *const c_void,
      version:  ProxyVersion,
      destroy:  ProxyDestroy,
      flush:    DisplayFlush,
      /// `wl_proxy_create_wrapper`, `wl_proxy_set_queue` and
      /// `wl_proxy_wrapper_destroy`, which put the answer on GPUI's own
      /// queue ([`queue_wake`]).
      queued:   Option<(CreateWrapper, SetQueue, ProxyDestroy)>,
   }

   // SAFETY: `callback` is libwayland's static `wl_callback_interface`.
   unsafe impl Send for WaylandWake {}
   // SAFETY: as above, never written.
   unsafe impl Sync for WaylandWake {}

   /// What wakes GPUI's `X11` loop from another thread: a request whose reply
   /// makes the socket readable.
   struct X11Wake {
      get_input_focus: GetInputFocus,
      discard_reply:   DiscardReply,
      flush:           XcbFlush,
   }

   type PrepareReadQueue = unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int;
   type PrepareRead = unsafe extern "C" fn(*mut c_void) -> c_int;
   type CancelRead = unsafe extern "C" fn(*mut c_void);
   type GetFd = unsafe extern "C" fn(*mut c_void) -> c_int;

   /// What [`input_waiting`] asks libwayland: `wl_display_prepare_read_queue`,
   /// `wl_display_prepare_read`, `wl_display_cancel_read` and
   /// `wl_display_get_fd`.
   struct WaylandRead {
      prepare_queue: PrepareReadQueue,
      prepare:       PrepareRead,
      cancel:        CancelRead,
      fd:            GetFd,
   }

   static DISPATCH_QUEUE: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
   static DISPATCH_PENDING: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
   static WAYLAND_WAKE: OnceLock<WaylandWake> = OnceLock::new();
   static WAYLAND_READ: OnceLock<WaylandRead> = OnceLock::new();
   static X11_WAKE: OnceLock<X11Wake> = OnceLock::new();
   /// The `wl_display` GPUI's `wl_keyboard` events last came in on. Not
   /// that of any hooked dispatch: Discord holds more than one connection,
   /// and a wake on another one's display woke nothing, or with the queue
   /// of GPUI's aborted libwayland ("Proxy and queue point to different
   /// wl_displays", task B85).
   static DISPLAY: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
   /// The `wl_keyboard` and its implementation, as [`KEYBOARD`] last got them.
   static KEYBOARD_PROXY: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
   static KEYBOARD_IMPL: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
   /// `wl_keyboard`'s `wl_message`s for `key` and `modifiers`, once seen.
   static KEY_MESSAGE: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
   static MODIFIERS_MESSAGE: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
   /// The last keyboard serial and key time the compositor sent.
   static SERIAL: AtomicU32 = AtomicU32::new(0);
   static TIME: AtomicU32 = AtomicU32::new(0);
   /// The last `wl_keyboard.modifiers`: depressed, latched, locked, group.
   static MODIFIER_STATE: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];
   /// Sent keys waiting for GPUI's Wayland thread, as evdev code and
   /// modifier mask.
   static WAYLAND_SENT: Mutex<VecDeque<(u32, u32)>> = Mutex::new(VecDeque::new());
   static WAYLAND_PENDING: AtomicBool = AtomicBool::new(false);
   /// The `wl_callback`s [`queue_wake`] made that GPUI's thread has not
   /// destroyed yet.
   static WAKES: Mutex<Vec<usize>> = Mutex::new(Vec::new());
   /// The `xcb_connection_t` GPUI reads events from.
   static CONNECTION: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
   /// The last `X11` key, button or motion event, whose windows, time and
   /// place sent keys copy.
   static X11_TEMPLATE: Mutex<Option<[u8; 32]>> = Mutex::new(None);
   /// Sent key events waiting for [`next_event`] to hand them out.
   static X11_SENT: Mutex<VecDeque<[u8; 32]>> = Mutex::new(VecDeque::new());
   static X11_PENDING: AtomicBool = AtomicBool::new(false);
   /// The real events behind a press a plugin still handles
   /// ([`crate::key_order`]): `wl_keyboard` ones by opcode, `wl_message` and
   /// words, and xcb ones as the allocation xcb hands its caller.
   static WAYLAND_WAITING: Mutex<Waiting<WaylandEvent>> = Mutex::new(Waiting::new());
   static X11_WAITING: Mutex<Waiting<XcbEvent>> = Mutex::new(Waiting::new());

   type WaylandEvent = (u32, usize, [u64; 5]);

   struct XcbEvent(*mut u8);

   // SAFETY: the one pointer to a `malloc`ed event, which any thread may
   // read and free.
   unsafe impl Send for XcbEvent {}

   /// The event queue GPUI's `wl_keyboard` events come in on, named as
   /// [`DISPATCHING`] names it; 0 until one came.
   static KEYBOARD_QUEUE: AtomicUsize = AtomicUsize::new(0);

   thread_local! {
      /// The queue the innermost dispatch detour on this thread is
      /// dispatching, 0 outside them: a `wl_event_queue`'s address, or for
      /// `wl_display_dispatch_pending` its display's address with the low
      /// bit set.
      static DISPATCHING: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
      /// The `wl_display` of the innermost dispatch detour on this thread.
      static DISPATCH_DISPLAY: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
   }

   /// Runs `dispatch` with [`DISPATCHING`] naming `queue` and
   /// [`DISPATCH_DISPLAY`] `display`.
   fn dispatching(display: *mut c_void, queue: usize, dispatch: impl FnOnce() -> c_int) -> c_int {
      let outer = DISPATCHING.replace(queue);
      let outer_display = DISPATCH_DISPLAY.replace(display as usize);
      let dispatched = dispatch();
      DISPATCHING.set(outer);
      DISPATCH_DISPLAY.set(outer_display);
      dispatched
   }

   pub fn tap_modifiers() -> phoenix_runtime::TapModifiers {
      let state = MODIFIERS.load(Ordering::Relaxed);
      phoenix_runtime::TapModifiers {
         ctrl:  state & CONTROL != 0,
         shift: state & SHIFT != 0,
      }
   }

   /// Hooks both libraries before GPUI connects, loading libwayland-client
   /// early when it is installed. libxkbcommon-x11, which Discord links,
   /// always loads libxcb.
   pub fn install() {
      if let Some(xcb) = open(c"libxcb.so.1") {
         attach(xcb, c"xcb_poll_for_event", poll_detour as *const (), &POLL);
         attach(xcb, c"xcb_wait_for_event", wait_detour as *const (), &WAIT);
         if let (Some(focus), Some(discard), Some(flush)) = (
            sym(xcb, c"xcb_get_input_focus"),
            sym(xcb, c"xcb_discard_reply"),
            sym(xcb, c"xcb_flush"),
         ) {
            // SAFETY: libxcb's functions with these signatures; a cookie is
            // a struct of one `unsigned int`, returned as one.
            let _ = X11_WAKE.set(unsafe {
               X11Wake {
                  get_input_focus: std::mem::transmute::<*mut c_void, GetInputFocus>(focus),
                  discard_reply:   std::mem::transmute::<*mut c_void, DiscardReply>(discard),
                  flush:           std::mem::transmute::<*mut c_void, XcbFlush>(flush),
               }
            });
         }
      }
      let Some(wayland) = open(c"libwayland-client.so.0") else {
         log::info!("shortcuts: no libwayland-client, X11 keys only");
         return;
      };
      // SAFETY: a live handle and a NUL-terminated name.
      let get_class = unsafe { libc::dlsym(wayland, c"wl_proxy_get_class".as_ptr()) };
      if get_class.is_null() {
         log::warn!("shortcuts: libwayland-client has no wl_proxy_get_class");
         return;
      }
      // SAFETY: `wl_proxy_get_class` has this signature.
      let _ = GET_CLASS.set(unsafe { std::mem::transmute::<*mut c_void, GetClass>(get_class) });
      attach(
         wayland,
         c"wl_proxy_add_dispatcher",
         add_dispatcher_detour as *const (),
         &ADD_DISPATCHER,
      );
      attach(
         wayland,
         c"wl_display_dispatch_queue_pending",
         dispatch_queue_detour as *const (),
         &DISPATCH_QUEUE,
      );
      attach(
         wayland,
         c"wl_display_dispatch_pending",
         dispatch_pending_detour as *const (),
         &DISPATCH_PENDING,
      );
      if let (Some(prepare_queue), Some(prepare), Some(cancel), Some(fd)) = (
         sym(wayland, c"wl_display_prepare_read_queue"),
         sym(wayland, c"wl_display_prepare_read"),
         sym(wayland, c"wl_display_cancel_read"),
         sym(wayland, c"wl_display_get_fd"),
      ) {
         // SAFETY: libwayland-client's functions with these signatures.
         let _ = WAYLAND_READ.set(unsafe {
            WaylandRead {
               prepare_queue: std::mem::transmute::<*mut c_void, PrepareReadQueue>(prepare_queue),
               prepare:       std::mem::transmute::<*mut c_void, PrepareRead>(prepare),
               cancel:        std::mem::transmute::<*mut c_void, CancelRead>(cancel),
               fd:            std::mem::transmute::<*mut c_void, GetFd>(fd),
            }
         });
      }
      if let (Some(marshal), Some(callback), Some(version), Some(destroy), Some(flush)) = (
         sym(wayland, c"wl_proxy_marshal_flags"),
         sym(wayland, c"wl_callback_interface"),
         sym(wayland, c"wl_proxy_get_version"),
         sym(wayland, c"wl_proxy_destroy"),
         sym(wayland, c"wl_display_flush"),
      ) {
         let queued = match (
            sym(wayland, c"wl_proxy_create_wrapper"),
            sym(wayland, c"wl_proxy_set_queue"),
            sym(wayland, c"wl_proxy_wrapper_destroy"),
         ) {
            // SAFETY: libwayland-client's functions with these signatures.
            (Some(wrap), Some(set_queue), Some(unwrap)) => Some(unsafe {
               (
                  std::mem::transmute::<*mut c_void, CreateWrapper>(wrap),
                  std::mem::transmute::<*mut c_void, SetQueue>(set_queue),
                  std::mem::transmute::<*mut c_void, ProxyDestroy>(unwrap),
               )
            }),
            _ => None,
         };
         // SAFETY: libwayland-client's functions with these signatures, and
         // its static interface.
         let _ = WAYLAND_WAKE.set(unsafe {
            WaylandWake {
               marshal: std::mem::transmute::<*mut c_void, MarshalFlags>(marshal),
               callback: callback.cast_const(),
               version: std::mem::transmute::<*mut c_void, ProxyVersion>(version),
               destroy: std::mem::transmute::<*mut c_void, ProxyDestroy>(destroy),
               flush: std::mem::transmute::<*mut c_void, DisplayFlush>(flush),
               queued,
            }
         });
      }
   }

   fn sym(lib: *mut c_void, name: &CStr) -> Option<*mut c_void> {
      // SAFETY: a live handle and a NUL-terminated name.
      let found = unsafe { libc::dlsym(lib, name.as_ptr()) };
      (!found.is_null()).then_some(found)
   }

   /// The evdev code for a key name `ui.send-key` takes: a letter, a digit,
   /// a US punctuation key, `Escape`, `Tab`, `Enter` (or `Return`), `Space`,
   /// `Up`, `Down`, `Left`, `Right`, `Home`, `End`, `PageUp` or `PageDown`.
   fn evdev(name: &str) -> Option<u32> {
      const NAMED: [(&str, u32); 13] = [
         ("Escape", 1),
         ("Tab", 15),
         ("Enter", 28),
         ("Return", 28),
         ("Space", 57),
         ("Home", 102),
         ("Up", 103),
         ("PageUp", 104),
         ("Left", 105),
         ("Right", 106),
         ("End", 107),
         ("Down", 108),
         ("PageDown", 109),
      ];

      if let Some(&(_, code)) = NAMED.iter().find(|(named, _)| *named == name) {
         return Some(code);
      }
      let [letter] = name.as_bytes() else {
         return None;
      };
      let letter = letter.to_ascii_uppercase();
      if !letter.is_ascii_graphic() {
         return None;
      }
      (2..58).find(|&code| key(code) == Some(letter))
   }

   /// The modifier mask, in `X11` state and Wayland keymap bits alike.
   const fn mask(ctrl: bool, shift: bool, alt: bool) -> u32 {
      (if ctrl { CONTROL } else { 0 }) | (if shift { SHIFT } else { 0 }) | (if alt { ALT } else { 0 })
   }

   /// Queues a press and a release of `key` for GPUI's thread and wakes it.
   /// They go to GPUI's own dispatcher, never through [`filter`].
   pub fn send_key(key: &SentKey) -> Result<(), UiRefusal> {
      let code = evdev(&key.key).ok_or(UiRefusal::Invalid)?;
      send_code(code, mask(key.ctrl, key.shift, key.alt))
   }

   /// [`send_key`] by evdev code and modifier mask, for keys the runtime
   /// presses itself that plugins cannot send, like F6 (64).
   pub fn send_code(code: u32, mods: u32) -> Result<(), UiRefusal> {
      let display = DISPLAY.load(Ordering::Acquire);
      if !display.is_null() && !KEYBOARD_PROXY.load(Ordering::Acquire).is_null() {
         let wake = WAYLAND_WAKE.get().ok_or(UiRefusal::Failed)?;
         // The dispatcher gets each event's `wl_message`, known once a real
         // key and modifiers event came through, and only in a dispatch of
         // the queue they came in on, known once one came in a hooked one.
         if KEY_MESSAGE.load(Ordering::Relaxed).is_null()
            || MODIFIERS_MESSAGE.load(Ordering::Relaxed).is_null()
            || KEYBOARD_QUEUE.load(Ordering::Acquire) == 0
         {
            return Err(UiRefusal::Failed);
         }
         WAYLAND_SENT
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back((code, mods));
         WAYLAND_PENDING.store(true, Ordering::Release);
         wake_wayland(wake, display);
         return Ok(());
      }
      let connection = CONNECTION.load(Ordering::Acquire);
      let template = *X11_TEMPLATE.lock().unwrap_or_else(PoisonError::into_inner);
      let (false, Some(template), Some(wake)) = (connection.is_null(), template, X11_WAKE.get())
      else {
         return Err(UiRefusal::Failed);
      };
      {
         let mut sent = X11_SENT.lock().unwrap_or_else(PoisonError::into_inner);
         sent.push_back(x11_key(template, code, mods, true));
         sent.push_back(x11_key(template, code, mods, false));
      }
      X11_PENDING.store(true, Ordering::Release);
      wake_x11(wake, connection);
      Ok(())
   }

   fn wake_x11(wake: &X11Wake, connection: *mut c_void) {
      // SAFETY: `connection` is GPUI's live connection, which libxcb locks
      // for each call.
      unsafe {
         let cookie = (wake.get_input_focus)(connection);
         (wake.discard_reply)(connection, cookie);
         (wake.flush)(connection);
      }
   }

   fn wake_wayland(wake: &WaylandWake, display: *mut c_void) {
      if queue_wake(wake, display) {
         return;
      }
      // SAFETY: `display` is GPUI's live `wl_display`; libwayland locks
      // it, so another thread may send. The callback is destroyed at
      // once, and libwayland drops its answer.
      unsafe {
         let callback = (wake.marshal)(
            display,
            0,
            wake.callback,
            (wake.version)(display),
            0,
            ptr::null_mut::<c_void>(),
         );
         if !callback.is_null() {
            (wake.destroy)(callback);
         }
         (wake.flush)(display);
      }
   }

   /// Wakes GPUI's thread to look at the keys that wait.
   fn wake_gpui() {
      let display = DISPLAY.load(Ordering::Acquire);
      let connection = CONNECTION.load(Ordering::Acquire);
      if !display.is_null() {
         if let Some(wake) = WAYLAND_WAKE.get() {
            wake_wayland(wake, display);
         }
      } else if !connection.is_null()
         && let Some(wake) = X11_WAKE.get()
      {
         wake_x11(wake, connection);
      }
   }

   /// What evdev `code` going down or up is to [`crate::key_order`]. None
   /// for a repeat of a taken key, which is the plugin's already.
   fn kind(code: u32, pressed: bool) -> Option<Kind> {
      // Both Ctrls, Shifts, Alts and Supers, and Caps Lock.
      if matches!(code, 29 | 42 | 54 | 56 | 58 | 97 | 100 | 125 | 126) {
         Some(Kind::Rest)
      } else if !pressed {
         Some(Kind::Release(code))
      } else if HELD.contains(code) {
         None
      } else {
         Some(Kind::Press(code))
      }
   }

   /// Puts `event` behind the ones in `waiting`, or gives it back when it
   /// goes to [`filter`] now.
   fn wait_turn<E>(
      waiting: &Mutex<Waiting<E>>,
      sent: &AtomicBool,
      kind: Kind,
      event: E,
   ) -> Option<E> {
      let mut events = waiting.lock().unwrap_or_else(PoisonError::into_inner);
      if !events.next_waits(kind, key_order::busy(sent)) || !key_order::wake_when_done(wake_gpui) {
         return Some(event);
      }
      events.push(kind, event);
      drop(events);
      if matches!(kind, Kind::Press(_)) {
         // As on every keyboard, the next key ends the last one's repeat,
         // which else would keep this one waiting.
         stop_repeat(None);
      }
      None
   }

   /// The next event in `waiting` whose turn it is. Leaves GPUI to be woken
   /// again while some still wait.
   fn next_turn<E>(waiting: &Mutex<Waiting<E>>, sent: &AtomicBool) -> Option<E> {
      let mut events = waiting.lock().unwrap_or_else(PoisonError::into_inner);
      if events.is_empty() {
         return None;
      }
      let event = events.pop(key_order::busy(sent));
      if events.is_empty() {
         key_order::none_wait();
      } else if event.is_none() && !key_order::wake_when_done(wake_gpui) {
         return events.pop(false);
      }
      event
   }

   /// Wakes GPUI's thread with a `wl_display.sync` whose answer goes on the
   /// queue its `wl_keyboard` events come in on, kept until that thread
   /// takes the sent keys ([`drop_wakes`]). A wake whose callback is
   /// destroyed at once has its answer dropped, which leaves GPUI's queue
   /// empty: under load the sent keys then waited up to 7 s for some other
   /// event on it, and went to Discord in one dispatch of up to 320 keys
   /// (task B85). False when GPUI's keyboard is on the default queue or
   /// libwayland lacks the wrapper calls: the caller wakes as before.
   fn queue_wake(wake: &WaylandWake, display: *mut c_void) -> bool {
      let queue = KEYBOARD_QUEUE.load(Ordering::Acquire);
      let Some((wrap, set_queue, unwrap)) = wake.queued else {
         return false;
      };
      if queue == 0 || queue & 1 == 1 {
         return false;
      }
      // SAFETY: `display` is GPUI's live `wl_display` and `queue` its live
      // `wl_event_queue`, which GPUI keeps for its connection's life;
      // libwayland locks the display for each call, so another thread may
      // make them. The wrapper only carries the queue to the new callback.
      unsafe {
         let wrapper = wrap(display);
         if wrapper.is_null() {
            return false;
         }
         set_queue(wrapper, queue as *mut c_void);
         let callback = (wake.marshal)(
            wrapper,
            0,
            wake.callback,
            (wake.version)(wrapper),
            0,
            ptr::null_mut::<c_void>(),
         );
         unwrap(wrapper);
         if callback.is_null() {
            return false;
         }
         WAKES.lock().unwrap_or_else(PoisonError::into_inner).push(callback as usize);
         (wake.flush)(display);
      }
      true
   }

   /// Destroys the callbacks [`queue_wake`] made, on GPUI's thread once it
   /// took the sent keys: an answer still on its way is dropped.
   fn drop_wakes() {
      let wakes = std::mem::take(&mut *WAKES.lock().unwrap_or_else(PoisonError::into_inner));
      let Some(wake) = WAYLAND_WAKE.get() else {
         return;
      };
      for callback in wakes {
         // SAFETY: a `wl_callback` queue_wake made and nothing else holds.
         unsafe { (wake.destroy)(callback as *mut c_void) };
      }
   }

   /// An `X11` key press or release of evdev `code` with modifier mask
   /// `mods`, copying the windows, time and place of `template`.
   fn x11_key(template: [u8; 32], code: u32, mods: u32, pressed: bool) -> [u8; 32] {
      const EVDEV: u32 = 8;
      let mut event = template;
      event[0] = if pressed { 2 } else { 3 };
      event[1] = u8::try_from(code + EVDEV).unwrap_or(0);
      let state = u16::from_ne_bytes([template[28], template[29]]);
      let held = u16::try_from(mods).unwrap_or(0);
      let state = (state & !u16::try_from(SHIFT | CONTROL | ALT).unwrap_or(0)) | held;
      event[28..30].copy_from_slice(&state.to_ne_bytes());
      event
   }

   /// Inside a dispatch of the `wl_keyboard`'s own queue: hands the sent
   /// keys to its dispatcher, each a press and a release, with
   /// `wl_keyboard.modifiers` around them when their modifiers differ from
   /// those held. Returns how many events it dispatched.
   ///
   /// Any other dispatch leaves them waiting: Mesa's Vulkan WSI dispatches
   /// its own queue on GPUI's thread, outside wayland-backend's dispatch,
   /// whose dispatcher panics there ("cannot access a scoped thread local
   /// variable without calling `set` first").
   fn dispatch_sent() -> c_int {
      const KEY: u32 = 3;
      const MODIFIERS_EVENT: u32 = 4;

      let queue = DISPATCHING.get();
      if queue == 0 || queue != KEYBOARD_QUEUE.load(Ordering::Acquire) {
         return 0;
      }
      // Before the keys are taken: a key sent after keeps its wake.
      drop_wakes();
      if !WAYLAND_PENDING.swap(false, Ordering::AcqRel) {
         return 0;
      }
      let keys = std::mem::take(&mut *WAYLAND_SENT.lock().unwrap_or_else(PoisonError::into_inner));
      let proxy = KEYBOARD_PROXY.load(Ordering::Acquire);
      let implementation = KEYBOARD_IMPL.load(Ordering::Acquire);
      let Some(&dispatcher) = KEYBOARD.get() else {
         return 0;
      };
      if proxy.is_null() {
         return 0;
      }
      let serial = SERIAL.load(Ordering::Relaxed);
      let time = TIME.load(Ordering::Relaxed);
      let [depressed, latched, locked, group] =
         MODIFIER_STATE.each_ref().map(|word| word.load(Ordering::Relaxed));
      let send = |opcode: u32, message: &AtomicPtr<c_void>, words: &[u32]| {
         let args = words.iter().map(|&word| u64::from(word)).collect::<Vec<_>>();
         // SAFETY: the dispatcher libwayland would call for this event on
         // this `wl_keyboard`, with its arguments as `wl_argument` words.
         unsafe {
            dispatcher(
               implementation.cast_const(),
               proxy,
               opcode,
               message.load(Ordering::Relaxed).cast_const(),
               args.as_ptr(),
            )
         };
      };
      let mut count = 0;
      for (code, mods) in keys {
         let differs = mods != depressed || latched != 0;
         if differs {
            send(MODIFIERS_EVENT, &MODIFIERS_MESSAGE, &[serial, mods, 0, locked, group]);
         }
         send(KEY, &KEY_MESSAGE, &[serial, time, code, 1]);
         send(KEY, &KEY_MESSAGE, &[serial, time, code, 0]);
         if differs {
            send(MODIFIERS_EVENT, &MODIFIERS_MESSAGE, &[
               serial, depressed, latched, locked, group,
            ]);
         }
         count += if differs { 4 } else { 2 };
      }
      count
   }

   /// Inside a dispatch of the `wl_keyboard`'s own queue: hands on the real
   /// events whose turn came. Returns how many.
   fn dispatch_waiting() -> c_int {
      let queue = DISPATCHING.get();
      if queue == 0 || queue != KEYBOARD_QUEUE.load(Ordering::Acquire) {
         return 0;
      }
      let mut count = 0;
      while let Some((opcode, message, args)) = next_turn(&WAYLAND_WAITING, &WAYLAND_PENDING) {
         // SAFETY: an event `keyboard_detour` got for this `wl_keyboard`,
         // with the arguments it came with.
         unsafe {
            keyboard_event(
               KEYBOARD_IMPL.load(Ordering::Acquire).cast_const(),
               KEYBOARD_PROXY.load(Ordering::Acquire),
               opcode,
               message as *const c_void,
               args.as_ptr(),
            )
         };
         count += 1;
      }
      count
   }

   unsafe extern "C" fn dispatch_queue_detour(display: *mut c_void, queue: *mut c_void) -> c_int {
      dispatching(display, queue as usize, || {
         // The keys a plugin sent for a press go before those typed after it.
         let sent = dispatch_sent() + dispatch_waiting();
         // SAFETY: sunhook filled the slot with the original before hooking.
         let original = unsafe {
            std::mem::transmute::<*mut c_void, DispatchQueue>(
               DISPATCH_QUEUE.load(Ordering::Acquire),
            )
         };
         // SAFETY: forwards the caller's arguments.
         let dispatched = unsafe { original(display, queue) };
         if dispatched < 0 { dispatched } else { dispatched + sent }
      })
   }

   unsafe extern "C" fn dispatch_pending_detour(display: *mut c_void) -> c_int {
      // Should libwayland go through the hooked
      // `wl_display_dispatch_queue_pending` inside, that detour names the
      // default queue by its address instead; the innermost name is the one
      // `keyboard_detour` records, so the gate matches either way.
      dispatching(display, display as usize | 1, || {
         let sent = dispatch_sent() + dispatch_waiting();
         // SAFETY: sunhook filled the slot with the original before hooking.
         let original = unsafe {
            std::mem::transmute::<*mut c_void, DispatchPending>(
               DISPATCH_PENDING.load(Ordering::Acquire),
            )
         };
         // SAFETY: forwards the caller's argument.
         let dispatched = unsafe { original(display) };
         if dispatched < 0 { dispatched } else { dispatched + sent }
      })
   }

   fn open(name: &CStr) -> Option<*mut c_void> {
      // SAFETY: a NUL-terminated library name.
      let lib = unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_NOW) };
      (!lib.is_null()).then_some(lib)
   }

   fn attach(lib: *mut c_void, name: &CStr, detour: *const (), slot: &'static AtomicPtr<c_void>) {
      // SAFETY: a live handle and a NUL-terminated name.
      let target = NonNull::new(unsafe { libc::dlsym(lib, name.as_ptr()) });
      let (Some(target), Some(detour)) = (target, NonNull::new(detour.cast_mut().cast())) else {
         log::warn!("shortcuts: {} not found", name.to_string_lossy());
         return;
      };
      // SAFETY: each detour has its target's C signature and reads the
      // original from `slot`, which sunhook fills before the jump.
      match unsafe { Inline::attach_into(target, detour, slot) } {
         Ok(_) => log::info!("shortcuts: hooked {}", name.to_string_lossy()),
         Err(err) => log::warn!("shortcuts: {}: {err}", name.to_string_lossy()),
      }
   }

   /// The [`Shortcut::key`] for evdev `code`: `A`-`Z`, `0`-`9`, the US
   /// punctuation keys as their unshifted character, Space as `b' '`, and
   /// Escape, Backspace, Tab, Enter and the arrows as their [`ShortcutSpec`]
   /// codes. Codes name physical keys, so keys follow their place on a US QWERTY
   /// keyboard whatever the layout.
   fn key(code: u32) -> Option<u8> {
      const ROWS: [(u32, &[u8]); 12] = [
         (1, &[ShortcutSpec::ESCAPE]),
         (2, b"1234567890-="),
         (14, &[ShortcutSpec::BACKSPACE]),
         (15, &[ShortcutSpec::TAB]),
         (16, b"QWERTYUIOP[]"),
         (28, &[ShortcutSpec::ENTER]),
         (30, b"ASDFGHJKL;'`"),
         (43, b"\\ZXCVBNM,./"),
         (57, b" "),
         (103, &[ShortcutSpec::UP]),
         (105, &[ShortcutSpec::LEFT, ShortcutSpec::RIGHT]),
         (108, &[ShortcutSpec::DOWN]),
      ];

      ROWS.iter().find_map(|&(first, keys)| {
         let at = usize::try_from(code.checked_sub(first)?).ok()?;
         keys.get(at).copied()
      })
   }

   /// The shortcut evdev `code` makes with modifier mask `mods`.
   fn shortcut(code: u32, mods: u32) -> Option<Shortcut> {
      Some(Shortcut {
         key:   key(code)?,
         ctrl:  mods & CONTROL != 0,
         shift: mods & SHIFT != 0,
         alt:   mods & ALT != 0,
      })
   }

   /// Ctrl+Shift+C, which opens the devtools rather than a plugin's handlers.
   const fn devtools(shortcut: Shortcut) -> bool {
      shortcut.key == b'C' && shortcut.ctrl && shortcut.shift && !shortcut.alt
   }

   /// Whether Discord loses the key with evdev `code`. Releases and repeats of
   /// a taken key go with it, so GPUI never sees half a key; each repeat runs
   /// the handlers again, marked as one.
   fn filter(code: u32, pressed: bool, mods: u32) -> bool {
      if !pressed {
         return HELD.remove(code);
      }
      let Some(shortcut) = shortcut(code, mods) else {
         return false;
      };
      if HELD.contains(code) {
         if !devtools(shortcut) {
            fire(shortcut, true);
         }
         return true;
      }
      let taken = if devtools(shortcut) {
         // Opening spawns a browser, which must not block GPUI's thread.
         std::thread::spawn(phoenix_ui_desktop::open_devtools);
         true
      } else {
         // Plain keys too: a plugin that holds one takes it from typing.
         fire(shortcut, false)
      };
      if taken {
         HELD.insert(code);
      }
      taken
   }

   /// Runs the handlers of `shortcut` when a plugin holds it, as
   /// [`crate::shortcuts::take_key`]; tests also see each call.
   fn fire(shortcut: Shortcut, repeat: bool) -> bool {
      #[cfg(test)]
      tests::FIRED
         .lock()
         .unwrap_or_else(PoisonError::into_inner)
         .push((shortcut, std::time::Instant::now()));
      crate::shortcuts::take_key(shortcut, repeat)
   }

   /// Starts repeating `shortcut`, taken with evdev `code` on Wayland, at the
   /// compositor's delay and rate. Wayland compositors never repeat keys:
   /// GPUI repeats them itself, and never sees a taken key.
   fn start_repeat(code: u32, shortcut: Shortcut) {
      let rate = REPEAT_RATE.load(Ordering::Relaxed);
      if rate == 0 {
         return;
      }
      let delay = Duration::from_millis(u64::from(REPEAT_DELAY.load(Ordering::Relaxed)));
      *REPEAT.lock().unwrap_or_else(PoisonError::into_inner) = Some(Repeat {
         code,
         shortcut,
         next: Instant::now() + delay,
         every: Duration::from_secs(1) / rate,
      });
      REPEATER.get_or_init(|| {
         if let Err(err) = std::thread::Builder::new()
            .name("sunbird-key-repeat".to_owned())
            .spawn(repeater)
         {
            log::warn!("shortcuts: no key repeat: {err}");
         }
      });
      REPEAT_WAKE.notify_one();
   }

   /// Stops the repeat of evdev `code`, or of any key for `None`. No repeat
   /// runs after it returns.
   fn stop_repeat(code: Option<u32>) {
      let mut repeat = REPEAT.lock().unwrap_or_else(PoisonError::into_inner);
      if repeat.as_ref().is_some_and(|held| code.is_none_or(|code| held.code == code)) {
         *repeat = None;
      }
   }

   /// How soon [`repeater`] looks again when a repeat is due while
   /// [`input_waiting`].
   const INPUT_RECHECK: Duration = Duration::from_millis(5);

   /// Whether GPUI's Wayland connection has input GPUI has not dispatched
   /// yet: bytes in the socket, or events read onto the keyboard's queue.
   /// The repeat runs by the clock on a thread of its own, while GPUI reads
   /// the key's release only when its thread gets to it: under load GPUI
   /// was seen busy for 4 s with a tapped Ctrl-o's release unread, and the
   /// repeat fired about 100 times meanwhile, going back through all of
   /// Discord's history (task B100). A held key's repeat only waits for
   /// GPUI to catch up. False when libwayland's functions or GPUI's
   /// keyboard are not known.
   fn input_waiting() -> bool {
      #[cfg(test)]
      if tests::INPUT_WAITING.load(Ordering::Relaxed) {
         return true;
      }
      let display = DISPLAY.load(Ordering::Acquire);
      let queue = KEYBOARD_QUEUE.load(Ordering::Acquire);
      let Some(read) = WAYLAND_READ.get() else {
         return false;
      };
      if display.is_null() || queue == 0 {
         return false;
      }
      // SAFETY: `display` is GPUI's live `wl_display` and `queue` the
      // `wl_event_queue` its keyboard's events come on (or, with the low
      // bit set, its default queue). libwayland lets any thread prepare a
      // read; one that succeeded is cancelled below. A GPUI read waiting on
      // it then returns with nothing read, and GPUI polls again.
      let prepared = unsafe {
         if queue & 1 == 1 {
            (read.prepare)(display)
         } else {
            (read.prepare_queue)(display, queue as *mut c_void)
         }
      };
      if prepared != 0 {
         // Events read onto the queue, not dispatched yet.
         return true;
      }
      // SAFETY: as above; poll only looks at the socket, reading nothing.
      unsafe {
         let mut socket = libc::pollfd {
            fd:      (read.fd)(display),
            events:  libc::POLLIN,
            revents: 0,
         };
         let ready = libc::poll(&raw mut socket, 1, 0);
         (read.cancel)(display);
         ready > 0 && socket.revents & libc::POLLIN != 0
      }
   }

   /// Runs the repeating key's handlers when each repeat is due and GPUI
   /// has read all its input ([`input_waiting`]). Fires with [`REPEAT`]
   /// locked, so [`stop_repeat`] waits out a repeat under way.
   fn repeater() {
      let mut repeat = REPEAT.lock().unwrap_or_else(PoisonError::into_inner);
      loop {
         let Some(held) = repeat.as_mut() else {
            repeat = REPEAT_WAKE.wait(repeat).unwrap_or_else(PoisonError::into_inner);
            continue;
         };
         let now = Instant::now();
         if now < held.next {
            let wait = held.next - now;
            repeat = REPEAT_WAKE
               .wait_timeout(repeat, wait)
               .unwrap_or_else(PoisonError::into_inner)
               .0;
            continue;
         }
         if input_waiting() {
            // GPUI has not read all its input yet, and the key's release
            // may be in it (task B100): look again shortly.
            repeat = REPEAT_WAKE
               .wait_timeout(repeat, INPUT_RECHECK)
               .unwrap_or_else(PoisonError::into_inner)
               .0;
            continue;
         }
         if fire(held.shortcut, true) {
            held.next = now + held.every;
         } else {
            // No plugin holds it any more.
            *repeat = None;
         }
      }
   }

   /// Frees the key events [`filter`] takes and reads the next one.
   fn next_event(connection: *mut c_void, slot: &AtomicPtr<c_void>) -> *mut u8 {
      const KEY_PRESS: u8 = 2;
      const KEY_RELEASE: u8 = 3;
      const FOCUS_OUT: u8 = 10;
      /// The first event kind of an extension, as XKB's modifier changes.
      const EXTENSION: u8 = 64;
      const EVDEV: u32 = 8;

      // SAFETY: sunhook filled `slot` with the original before hooking.
      let next =
         unsafe { std::mem::transmute::<*mut c_void, NextEvent>(slot.load(Ordering::Acquire)) };
      // Sent keys go only to the connection real keys come in on, GPUI's,
      // not to another one Discord reads (its global keys listener).
      let ours = connection == CONNECTION.load(Ordering::Acquire);
      if ours && let Some(sent) = next_sent() {
         return sent;
      }
      // Only GPUI's loop, which polls: a wake does not end a blocking wait.
      let may_wait = ours && ptr::eq(slot, &raw const POLL) && X11_WAKE.get().is_some();
      loop {
         let waited = if may_wait {
            next_turn(&X11_WAITING, &X11_PENDING)
         } else {
            None
         };
         let its_turn = waited.is_some();
         // SAFETY: forwards the caller's connection.
         let event = waited.map_or_else(|| unsafe { next(connection) }, |XcbEvent(event)| event);
         if event.is_null() {
            return event;
         }
         // SAFETY: every xcb event is at least 32 bytes; a key event has its
         // key code at 1 and its `u16` modifier state at 28.
         let (kind, code, state) = unsafe {
            (
               *event & 0x7F,
               u32::from(*event.add(1)),
               u32::from(event.add(28).cast::<u16>().read_unaligned()),
            )
         };
         if may_wait && !its_turn {
            let place = match kind {
               KEY_PRESS | KEY_RELEASE => self::kind(code.wrapping_sub(EVDEV), kind == KEY_PRESS),
               FOCUS_OUT => {
                  // As in `keyboard_detour`'s `LEAVE`.
                  if !X11_WAITING.lock().unwrap_or_else(PoisonError::into_inner).is_empty() {
                     key_order::let_go();
                  }
                  Some(Kind::Rest)
               },
               EXTENSION.. => Some(Kind::Rest),
               _ => None,
            };
            if let Some(place) = place
               && wait_turn(&X11_WAITING, &X11_PENDING, place, XcbEvent(event)).is_none()
            {
               continue;
            }
         }
         if kind == FOCUS_OUT && ours {
            // A key still down goes with focus, and its release never comes.
            HELD.clear();
         }
         let key = matches!(kind, KEY_PRESS | KEY_RELEASE)
            && filter(code.wrapping_sub(EVDEV), kind == KEY_PRESS, state);
         // X11 button, motion and crossing events carry the same modifier
         // field.
         if matches!(kind, 4..=8) {
            MODIFIERS.store(state, Ordering::Relaxed);
         }
         if matches!(kind, KEY_PRESS..=6) {
            let mut template = [0; 32];
            // SAFETY: as above, 32 readable bytes.
            unsafe { ptr::copy_nonoverlapping(event, template.as_mut_ptr(), 32) };
            *X11_TEMPLATE.lock().unwrap_or_else(PoisonError::into_inner) = Some(template);
            CONNECTION.store(connection, Ordering::Release);
         }
         if !key {
            return event;
         }
         // SAFETY: xcb hands the caller each event to free.
         unsafe { libc::free(event.cast()) };
      }
   }

   /// The next sent key event as xcb hands events out, in memory the caller
   /// frees.
   fn next_sent() -> Option<*mut u8> {
      if !X11_PENDING.load(Ordering::Acquire) {
         return None;
      }
      let mut sent = X11_SENT.lock().unwrap_or_else(PoisonError::into_inner);
      let event = sent.pop_front();
      if sent.is_empty() {
         X11_PENDING.store(false, Ordering::Release);
      }
      drop(sent);
      let event = event?;
      // SAFETY: a plain allocation, which xcb's callers free with `free`.
      let out = unsafe { libc::malloc(event.len()) }.cast::<u8>();
      if out.is_null() {
         return None;
      }
      // SAFETY: `out` holds `event.len()` bytes.
      unsafe { ptr::copy_nonoverlapping(event.as_ptr(), out, event.len()) };
      Some(out)
   }

   unsafe extern "C" fn poll_detour(connection: *mut c_void) -> *mut u8 {
      next_event(connection, &POLL)
   }

   unsafe extern "C" fn wait_detour(connection: *mut c_void) -> *mut u8 {
      next_event(connection, &WAIT)
   }

   /// Puts [`keyboard_detour`] in front of wayland-backend's dispatcher on
   /// each `wl_keyboard`.
   unsafe extern "C" fn add_dispatcher_detour(
      proxy: *mut c_void,
      dispatcher: Dispatcher,
      implementation: *const c_void,
      data: *mut c_void,
   ) -> c_int {
      // SAFETY: sunhook filled the slot with the original before hooking.
      let original = unsafe {
         std::mem::transmute::<*mut c_void, AddDispatcher>(ADD_DISPATCHER.load(Ordering::Acquire))
      };
      let keyboard = GET_CLASS.get().is_some_and(|get_class| {
         // SAFETY: `proxy` is live and has its interface from creation, whose
         // name is a static NUL-terminated string.
         unsafe {
            let class = get_class(proxy);
            !class.is_null() && CStr::from_ptr(class) == c"wl_keyboard"
         }
      });
      let wrapped = keyboard && ptr::fn_addr_eq(*KEYBOARD.get_or_init(|| dispatcher), dispatcher);
      let dispatcher = if wrapped { keyboard_detour } else { dispatcher };
      // SAFETY: forwards the caller's arguments.
      unsafe { original(proxy, dispatcher, implementation, data) }
   }

   /// Notes where `wl_keyboard`'s events come in and hands each to
   /// [`keyboard_event`] in its turn ([`crate::key_order`]).
   unsafe extern "C" fn keyboard_detour(
      implementation: *const c_void,
      proxy: *mut c_void,
      opcode: u32,
      message: *const c_void,
      args: *const u64,
   ) -> c_int {
      const LEAVE: u32 = 2;
      const KEY: u32 = 3;
      const MODIFIERS_EVENT: u32 = 4;

      KEYBOARD_PROXY.store(proxy, Ordering::Release);
      KEYBOARD_IMPL.store(implementation.cast_mut(), Ordering::Release);
      let queue = DISPATCHING.get();
      if queue != 0 {
         KEYBOARD_QUEUE.store(queue, Ordering::Release);
         DISPLAY.store(DISPATCH_DISPLAY.get() as *mut c_void, Ordering::Release);
      }
      // An event that waits comes back in a later dispatch of this queue,
      // so only one that came in a hooked dispatch may.
      if queue != 0 && WAYLAND_WAKE.get().is_some() {
         // SAFETY: as in `keyboard_event`: 4 arguments for a key, 5 for the
         // modifiers.
         let arg = |at: usize| unsafe { args.add(at).read() };
         let code = |at: usize| u32::try_from(arg(at) & u64::from(u32::MAX)).unwrap_or(0);
         let turn = match opcode {
            KEY => {
               kind(code(2), code(3) != 0).map(|kind| (kind, [arg(0), arg(1), arg(2), arg(3), 0]))
            },
            MODIFIERS_EVENT => Some((Kind::Rest, std::array::from_fn(arg))),
            LEAVE => {
               // The keys typed before it go to the window they were for.
               if !WAYLAND_WAITING.lock().unwrap_or_else(PoisonError::into_inner).is_empty() {
                  key_order::let_go();
                  dispatch_waiting();
               }
               None
            },
            _ => None,
         };
         if let Some((kind, words)) = turn {
            let event = (opcode, message as usize, words);
            if wait_turn(&WAYLAND_WAITING, &WAYLAND_PENDING, kind, event).is_none() {
               return 0;
            }
         }
      }
      // SAFETY: forwards the event as it came.
      unsafe { keyboard_event(implementation, proxy, opcode, message, args) }
   }

   /// Tracks `wl_keyboard.modifiers` and drops `wl_keyboard.key` events that
   /// [`filter`] takes.
   unsafe fn keyboard_event(
      implementation: *const c_void,
      proxy: *mut c_void,
      opcode: u32,
      message: *const c_void,
      args: *const u64,
   ) -> c_int {
      const ENTER: u32 = 1;
      const LEAVE: u32 = 2;
      const KEY: u32 = 3;
      const MODIFIERS_EVENT: u32 = 4;
      const REPEAT_INFO: u32 = 5;

      // SAFETY: libwayland passes the event's arguments, `enter(serial, ..)`,
      // `key(serial, time, key, state)`, `modifiers(serial, depressed,
      // latched, locked, group)` or `repeat_info(rate, delay)`, each a word
      // whose low half is the `u32` or `i32`.
      let word = |at: usize| unsafe { args.add(at).cast::<u32>().read() };
      match opcode {
         MODIFIERS_EVENT => {
            MODIFIERS_MESSAGE.store(message.cast_mut(), Ordering::Relaxed);
            SERIAL.store(word(0), Ordering::Relaxed);
            for (at, state) in MODIFIER_STATE.iter().enumerate() {
               state.store(word(at + 1), Ordering::Relaxed);
            }
            MODIFIERS.store(word(1) | word(2), Ordering::Relaxed);
         },
         ENTER => SERIAL.store(word(0), Ordering::Relaxed),
         LEAVE => {
            MODIFIERS.store(0, Ordering::Relaxed);
            MODIFIER_STATE[0].store(0, Ordering::Relaxed);
            MODIFIER_STATE[1].store(0, Ordering::Relaxed);
            // A key still down goes with focus, and its release never comes.
            HELD.clear();
            stop_repeat(None);
         },
         KEY => {
            KEY_MESSAGE.store(message.cast_mut(), Ordering::Relaxed);
            SERIAL.store(word(0), Ordering::Relaxed);
            TIME.store(word(1), Ordering::Relaxed);
            let (code, state) = (word(2), word(3));
            let mods = MODIFIERS.load(Ordering::Relaxed);
            // State 2, wl_keyboard 10's compositor repeat, is a repeat: the
            // compositor repeats this key, so the hook's own repeat stops.
            if state != 1 {
               stop_repeat(Some(code));
            }
            let fresh = state == 1 && !HELD.contains(code);
            if filter(code, state != 0, mods) {
               // No repeat for a key that waited with another behind it:
               // the later key ended it, as in `wait_turn`.
               let last = !WAYLAND_WAITING
                  .lock()
                  .unwrap_or_else(PoisonError::into_inner)
                  .has_press();
               if fresh
                  && last
                  && let Some(shortcut) = shortcut(code, mods)
                  && !devtools(shortcut)
               {
                  start_repeat(code, shortcut);
               }
               return 0;
            }
         },
         REPEAT_INFO => {
            // `repeat_info(rate, delay)`, both `int`; a negative one is none.
            let int = |at: usize| u32::try_from(word(at).cast_signed()).unwrap_or(0);
            REPEAT_RATE.store(int(0), Ordering::Relaxed);
            REPEAT_DELAY.store(int(1), Ordering::Relaxed);
         },
         _ => {},
      }
      let Some(dispatcher) = KEYBOARD.get() else {
         return 0;
      };
      // SAFETY: forwards the event to the dispatcher it was meant for.
      unsafe { dispatcher(implementation, proxy, opcode, message, args) }
   }

   #[cfg(test)]
   mod tests {
      use super::*;

      #[test]
      fn evdev_codes_name_keys() {
         assert_eq!(key(1), Some(0x1B));
         assert_eq!(key(57), Some(b' '));
         assert_eq!(key(36), Some(b'J'));
         assert_eq!(key(11), Some(b'0'));
         assert_eq!(key(12), Some(b'-'));
         assert_eq!(key(27), Some(b']'));
         assert_eq!(key(39), Some(b';'));
         assert_eq!(key(41), Some(b'`'));
         assert_eq!(key(43), Some(b'\\'));
         assert_eq!(key(44), Some(b'Z'));
         assert_eq!(key(53), Some(b'/'));
         assert_eq!(key(14), Some(ShortcutSpec::BACKSPACE));
         assert_eq!(key(15), Some(ShortcutSpec::TAB));
         assert_eq!(key(28), Some(ShortcutSpec::ENTER));
         assert_eq!(key(103), Some(ShortcutSpec::UP));
         assert_eq!(key(105), Some(ShortcutSpec::LEFT));
         assert_eq!(key(106), Some(ShortcutSpec::RIGHT));
         assert_eq!(key(108), Some(ShortcutSpec::DOWN));
         assert_eq!(key(102), None);
         assert_eq!(key(104), None);
         assert_eq!(key(107), None);
         assert_eq!(key(109), None);
         assert_eq!(key(29), None);
         assert_eq!(key(42), None);
         assert_eq!(key(54), None);
         assert_eq!(key(0), None);
         assert_eq!(key(200), None);
      }

      #[test]
      fn sent_key_names_map_to_evdev_codes() {
         assert_eq!(evdev("Escape"), Some(1));
         assert_eq!(evdev("Tab"), Some(15));
         assert_eq!(evdev("Space"), Some(57));
         assert_eq!(evdev("Up"), Some(103));
         assert_eq!(evdev("Down"), Some(108));
         assert_eq!(evdev("Home"), Some(102));
         assert_eq!(evdev("End"), Some(107));
         assert_eq!(evdev("PageUp"), Some(104));
         assert_eq!(evdev("PageDown"), Some(109));
         assert_eq!(evdev("J"), Some(36));
         assert_eq!(evdev("j"), Some(36));
         assert_eq!(evdev("Q"), Some(16));
         assert_eq!(evdev("M"), Some(50));
         assert_eq!(evdev("1"), Some(2));
         assert_eq!(evdev("0"), Some(11));
         assert_eq!(evdev("Left"), Some(105));
         assert_eq!(evdev("Right"), Some(106));
         assert_eq!(evdev("Enter"), Some(28));
         assert_eq!(evdev("Return"), Some(28));
         assert_eq!(evdev(","), Some(51));
         assert_eq!(evdev("/"), Some(53));
         assert_eq!(evdev("`"), Some(41));
         assert_eq!(evdev("-"), Some(12));
         for name in ["", "up", "left", "F1", "tab", "JJ", " ", "\u{1b}"] {
            assert_eq!(evdev(name), None, "{name:?}");
         }
      }

      #[test]
      fn sent_key_modifiers_map_to_mask_bits() {
         assert_eq!(mask(false, false, false), 0);
         assert_eq!(mask(true, false, false), CONTROL);
         assert_eq!(mask(false, true, false), SHIFT);
         assert_eq!(mask(false, false, true), ALT);
         assert_eq!(mask(true, true, true), 0b1101);
      }

      #[test]
      fn x11_sent_key_copies_its_template() {
         let mut template = [7; 32];
         template[0] = 6;
         // Lock (bit 1) and Shift held in the template's state.
         template[28..30].copy_from_slice(&0b11_u16.to_ne_bytes());
         let press = x11_key(template, 36, CONTROL, true);
         assert_eq!(press[0], 2);
         assert_eq!(press[1], 44);
         assert_eq!(u16::from_ne_bytes([press[28], press[29]]), 0b110);
         assert_eq!(press[2..28], template[2..28]);
         assert_eq!(press[30..], template[30..]);
         assert_eq!(x11_key(template, 36, 0, false)[0], 3);
      }

      /// Each [`fire`]: the shortcut and when.
      pub(super) static FIRED: Mutex<Vec<(Shortcut, std::time::Instant)>> = Mutex::new(Vec::new());
      /// Makes [`input_waiting`] say GPUI has input it has not read.
      pub(super) static INPUT_WAITING: AtomicBool = AtomicBool::new(false);
      /// Held by each test that presses keys through [`filter`] or the
      /// hooks, as they share [`HELD`], the repeat and [`FIRED`].
      static HOOKS: Mutex<()> = Mutex::new(());

      /// Waits, 6 s at most, until the worker is done with every taken press,
      /// which else reaches the next test's plugin.
      fn wait_for_plugins() {
         let deadline = Instant::now() + Duration::from_secs(6);
         let sent = AtomicBool::new(false);
         while crate::key_order::busy(&sent) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(1));
         }
      }

      /// Takes [`HOOKS`] and puts what the hooks remember back as at start,
      /// so the tests may run in any order.
      fn hooks() -> std::sync::MutexGuard<'static, ()> {
         let guard = HOOKS.lock().unwrap_or_else(PoisonError::into_inner);
         wait_for_plugins();
         WAYLAND_SENT.lock().unwrap_or_else(PoisonError::into_inner).clear();
         X11_SENT.lock().unwrap_or_else(PoisonError::into_inner).clear();
         WAYLAND_PENDING.store(false, Ordering::Release);
         X11_PENDING.store(false, Ordering::Release);
         FIRED.lock().unwrap_or_else(PoisonError::into_inner).clear();
         *crate::shortcuts::TEST_PLUGIN.lock().unwrap_or_else(PoisonError::into_inner) = None;
         for slot in [
            &DISPLAY,
            &KEYBOARD_PROXY,
            &KEYBOARD_IMPL,
            &KEY_MESSAGE,
            &MODIFIERS_MESSAGE,
            &CONNECTION,
         ] {
            slot.store(ptr::null_mut(), Ordering::Release);
         }
         for word in MODIFIER_STATE.iter().chain([
            &MODIFIERS,
            &SERIAL,
            &TIME,
            &X11_WAKES,
            &WAYLAND_WAKES,
            &WAYLAND_FLUSHES,
            &WAKES_DESTROYED,
            &OUT_OF_SCOPE,
         ]) {
            word.store(0, Ordering::Relaxed);
         }
         KEYBOARD_QUEUE.store(0, Ordering::Release);
         HELD.clear();
         *X11_TEMPLATE.lock().unwrap_or_else(PoisonError::into_inner) = None;
         DISPATCHED.lock().unwrap_or_else(PoisonError::into_inner).clear();
         GPUI_EVENTS.lock().unwrap_or_else(PoisonError::into_inner).clear();
         XCB_QUEUE.lock().unwrap_or_else(PoisonError::into_inner).clear();
         WAKES.lock().unwrap_or_else(PoisonError::into_inner).clear();
         guard
      }

      /// Saves the fake libxcb as [`install`] saves the real one.
      fn fake_xcb() {
         POLL.store(fake_poll as *mut c_void, Ordering::Release);
         let _ = X11_WAKE.set(X11Wake {
            get_input_focus: fake_get_input_focus,
            discard_reply:   fake_discard_reply,
            flush:           fake_xcb_flush,
         });
      }

      /// Saves the fake libwayland-client as [`install`] saves the real one,
      /// and GPUI's keyboard dispatcher. The fake `wl_proxy_marshal_flags`
      /// is sound only where a variadic call passes its arguments as a fixed
      /// one does.
      #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
      fn fake_wayland() {
         let _ = KEYBOARD.set(fake_keyboard);
         DISPATCH_PENDING.store(fake_pending as *mut c_void, Ordering::Release);
         DISPATCH_QUEUE.store(fake_queue as *mut c_void, Ordering::Release);
         let _ = WAYLAND_WAKE.set(WaylandWake {
            // SAFETY: on x86-64 and aarch64 Linux a variadic call passes
            // these arguments as a fixed one does; the fake reads no more.
            marshal:  unsafe {
               std::mem::transmute::<
                  unsafe extern "C" fn(
                     *mut c_void,
                     u32,
                     *const c_void,
                     u32,
                     u32,
                     *mut c_void,
                  ) -> *mut c_void,
                  MarshalFlags,
               >(fake_marshal)
            },
            callback: addr(&CALLBACK).cast_const(),
            version:  fake_version,
            destroy:  fake_destroy,
            flush:    fake_display_flush,
            queued:   Some((fake_wrap, fake_set_queue, fake_unwrap)),
         });
      }

      #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
      mod key_order;

      const K: u32 = 37;
      const PLAIN_K: Shortcut = Shortcut {
         key:   b'K',
         ctrl:  false,
         shift: false,
         alt:   false,
      };

      /// How often [`fire`] ran for plain K.
      fn fired_k() -> usize {
         FIRED
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .filter(|(shortcut, _)| *shortcut == PLAIN_K)
            .count()
      }

      /// Hands `wl_keyboard` event `opcode` with `words` to the hook, as
      /// libwayland does.
      fn wl_event(opcode: u32, words: &[u32]) {
         let args = words.iter().map(|&word| u64::from(word)).collect::<Vec<_>>();
         // SAFETY: the words this opcode's event carries; with no keyboard
         // dispatcher saved the hook forwards nothing.
         unsafe {
            keyboard_detour(
               addr(&IMPL_OBJ).cast_const(),
               addr(&PROXY_OBJ),
               opcode,
               addr(&KEY_MSG).cast_const(),
               args.as_ptr(),
            )
         };
      }

      /// Waits up to 20 s, robust under load, for plain K to have fired
      /// `count` times.
      fn wait_for_k(count: usize) {
         let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
         while fired_k() < count {
            assert!(
               std::time::Instant::now() < deadline,
               "K fired {} times, not {count}",
               fired_k()
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
         }
      }

      #[test]
      fn x11_repeats_of_held_key_run_its_handlers() {
         let _hooks = hooks();
         crate::shortcuts::hold(PLAIN_K);
         assert!(filter(K, true, 0));
         // X11 repeats a held key as more presses.
         assert!(filter(K, true, 0), "a repeat is taken");
         assert!(filter(K, true, 0));
         assert!(filter(K, false, 0), "its release goes with it");
         crate::shortcuts::release(PLAIN_K);
         assert_eq!(fired_k(), 3, "each repeat runs the handlers");
      }

      #[test]
      fn wayland_held_key_repeats_at_compositor_rate_until_release() {
         const REPEAT_INFO: u32 = 5;
         let _hooks = hooks();
         crate::shortcuts::hold(PLAIN_K);
         // 100 keys a second after 40 ms.
         wl_event(REPEAT_INFO, &[100, 40]);
         let pressed = std::time::Instant::now();
         wl_event(3, &[1, 100, K, 1]);
         wait_for_k(4);
         wl_event(3, &[1, 200, K, 0]);
         let fired = fired_k();
         std::thread::sleep(std::time::Duration::from_millis(150));
         assert_eq!(fired_k(), fired, "the release stops the repeat");
         let times = FIRED
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .map(|&(_, at)| at)
            .collect::<Vec<_>>();
         // Repeat n comes no sooner than the delay and n - 1 periods after
         // the press. Not each gap apart (task T92): `fire` notes its time
         // after the repeater read the clock that schedules the next one,
         // so a repeat held up under load notes a late time and the gap to
         // the next, on time, looks short.
         for (n, &at) in times.iter().enumerate().skip(1) {
            let earliest = std::time::Duration::from_millis(40 + 10 * (n as u64 - 1));
            assert!(at - pressed >= earliest, "repeat {n}: the delay, then the rate");
         }
         // A rate of 0 turns repeat off.
         wl_event(REPEAT_INFO, &[0, 40]);
         wl_event(3, &[1, 300, K, 1]);
         std::thread::sleep(std::time::Duration::from_millis(150));
         wl_event(3, &[1, 400, K, 0]);
         crate::shortcuts::release(PLAIN_K);
         assert_eq!(fired_k(), fired + 1, "one press, no repeat");
         wl_event(REPEAT_INFO, &[25, 600]);
      }

      /// Task B100: a tapped key's release still unread by a busy GPUI is no
      /// held key. Under load the repeat fired about 100 times before GPUI
      /// read Ctrl-o's release.
      #[test]
      fn wayland_repeat_waits_for_unread_input() {
         const REPEAT_INFO: u32 = 5;
         let _hooks = hooks();
         crate::shortcuts::hold(PLAIN_K);
         wl_event(REPEAT_INFO, &[100, 40]);
         // GPUI busy: the release is in its socket, not read yet.
         INPUT_WAITING.store(true, Ordering::Relaxed);
         wl_event(3, &[1, 100, K, 1]);
         std::thread::sleep(std::time::Duration::from_millis(200));
         assert_eq!(fired_k(), 1, "no repeat while input waits");
         // GPUI reads the release.
         INPUT_WAITING.store(false, Ordering::Relaxed);
         wl_event(3, &[1, 140, K, 0]);
         std::thread::sleep(std::time::Duration::from_millis(150));
         assert_eq!(fired_k(), 1, "a tap fires once");
         // A key really held repeats once GPUI has read its input.
         INPUT_WAITING.store(true, Ordering::Relaxed);
         wl_event(3, &[1, 300, K, 1]);
         std::thread::sleep(std::time::Duration::from_millis(100));
         assert_eq!(fired_k(), 2, "no repeat while input waits");
         INPUT_WAITING.store(false, Ordering::Relaxed);
         wait_for_k(4);
         wl_event(3, &[1, 900, K, 0]);
         crate::shortcuts::release(PLAIN_K);
         wl_event(REPEAT_INFO, &[25, 600]);
      }

      #[test]
      fn wayland_leave_frees_held_key() {
         const LEAVE: u32 = 2;
         const REPEAT_INFO: u32 = 5;
         let _hooks = hooks();
         crate::shortcuts::hold(PLAIN_K);
         wl_event(REPEAT_INFO, &[100, 40]);
         wl_event(3, &[1, 100, K, 1]);
         wait_for_k(2);
         // Focus goes with K still down: its release never comes.
         wl_event(LEAVE, &[2]);
         let fired = fired_k();
         std::thread::sleep(std::time::Duration::from_millis(150));
         assert_eq!(fired_k(), fired, "leaving stops the repeat");
         // Back in Discord, K pressed again runs its handlers.
         wl_event(3, &[3, 300, K, 1]);
         assert_eq!(fired_k(), fired + 1, "the next press is not lost");
         // A compositor that repeats keys itself (wl_keyboard 10, state 2)
         // takes over: each of its repeats fires, the hook's repeat stops.
         assert!(REPEAT.lock().unwrap_or_else(PoisonError::into_inner).is_some());
         wl_event(3, &[3, 350, K, 2]);
         assert!(fired_k() >= fired + 2, "the compositor's repeat fires");
         assert!(
            REPEAT.lock().unwrap_or_else(PoisonError::into_inner).is_none(),
            "no repeat of the hook's own beside it"
         );
         wl_event(3, &[3, 400, K, 0]);
         crate::shortcuts::release(PLAIN_K);
         wl_event(REPEAT_INFO, &[25, 600]);
      }

      #[test]
      fn plain_held_key_is_taken() {
         const J: u32 = 36;
         let _hooks = hooks();
         assert!(!filter(J, true, 0));
         let plain = Shortcut {
            key:   b'J',
            ctrl:  false,
            shift: false,
            alt:   false,
         };
         crate::shortcuts::hold(plain);
         assert!(!filter(J, true, SHIFT), "shift is matched exactly");
         assert!(filter(J, true, 0));
         assert!(filter(J, false, 0), "its release goes with it");
         crate::shortcuts::release(plain);
         assert!(!filter(J, true, 0));
      }

      /// What GPUI's `wl_keyboard` dispatcher got: opcode, `wl_message`,
      /// and the event's words.
      static DISPATCHED: Mutex<Vec<(u32, usize, Vec<u32>)>> = Mutex::new(Vec::new());
      /// Events the fake `xcb_poll_for_event` hands out.
      static XCB_QUEUE: Mutex<VecDeque<[u8; 32]>> = Mutex::new(VecDeque::new());
      /// How many times `send_key` woke each fake library.
      static X11_WAKES: AtomicU32 = AtomicU32::new(0);
      static WAYLAND_WAKES: AtomicU32 = AtomicU32::new(0);
      static WAYLAND_FLUSHES: AtomicU32 = AtomicU32::new(0);
      /// How many wake callbacks GPUI's thread destroyed.
      static WAKES_DESTROYED: AtomicU32 = AtomicU32::new(0);
      /// The display wrapper a wake is made on, and the display of Discord's
      /// other connection, which Mesa may dispatch through the same hooks.
      static WRAPPER_OBJ: u8 = 0;
      static OTHER_DISPLAY: u8 = 0;
      /// Stand-ins for libwayland's `wl_message`s and objects, by address.
      static KEY_MSG: u8 = 0;
      static MODIFIERS_MSG: u8 = 0;
      static ENTER_MSG: u8 = 0;
      static CALLBACK: u8 = 0;
      static CONNECTION_OBJ: u8 = 0;
      static DISPLAY_OBJ: u8 = 0;
      static PROXY_OBJ: u8 = 0;
      static IMPL_OBJ: u8 = 0;
      /// wayland-backend's event queue, which GPUI's `wl_keyboard` is on,
      /// and the one Mesa's Vulkan WSI dispatches by itself.
      /// Aligned, as a `wl_event_queue` is: a queue name with the low bit
      /// set is the default queue's.
      static GPUI_QUEUE: u64 = 0;
      static MESA_QUEUE: u64 = 0;
      /// Real `wl_keyboard` events waiting on [`GPUI_QUEUE`]: opcode,
      /// `wl_message` and words.
      static GPUI_EVENTS: Mutex<VecDeque<(u32, usize, Vec<u32>)>> = Mutex::new(VecDeque::new());
      /// Dispatcher calls made outside wayland-backend's scope, where the
      /// real dispatcher panics with "cannot access a scoped thread local
      /// variable without calling `set` first".
      static OUT_OF_SCOPE: AtomicU32 = AtomicU32::new(0);

      thread_local! {
         /// wayland-backend's `BACKEND` scoped thread local, set only
         /// around its own `wl_display_dispatch_queue_pending` call.
         static IN_SCOPE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
      }

      fn addr<T>(at: &'static T) -> *mut c_void {
         ptr::from_ref(at).cast_mut().cast()
      }

      /// wayland-backend's `Dispatcher::dispatch_pending`: sets its scope,
      /// then dispatches its own queue.
      fn backend_dispatch(display: *mut c_void) -> c_int {
         IN_SCOPE.with(|scope| scope.set(true));
         // SAFETY: the fake dispatch takes any display and queue.
         let dispatched = unsafe { dispatch_queue_detour(display, addr(&GPUI_QUEUE)) };
         IN_SCOPE.with(|scope| scope.set(false));
         dispatched
      }

      /// Mesa's Vulkan WSI: dispatches its own queue on GPUI's thread while
      /// presenting, with no wayland-backend scope.
      fn mesa_dispatch(display: *mut c_void) -> c_int {
         // SAFETY: as above.
         unsafe { dispatch_queue_detour(display, addr(&MESA_QUEUE)) }
      }

      /// `wl_display_dispatch_queue_pending`: hands [`GPUI_QUEUE`]'s real
      /// events to the `wl_keyboard`'s dispatcher, as libwayland does.
      unsafe extern "C" fn fake_queue(_display: *mut c_void, queue: *mut c_void) -> c_int {
         if queue != addr(&GPUI_QUEUE) {
            return 0;
         }
         let events = std::mem::take(&mut *GPUI_EVENTS.lock().unwrap());
         let count = c_int::try_from(events.len()).unwrap();
         for (opcode, message, words) in events {
            let args = words.iter().map(|&word| u64::from(word)).collect::<Vec<_>>();
            // SAFETY: the words this opcode's event carries.
            unsafe {
               keyboard_detour(
                  addr(&IMPL_OBJ).cast_const(),
                  addr(&PROXY_OBJ),
                  opcode,
                  message as *const c_void,
                  args.as_ptr(),
               )
            };
         }
         count
      }

      unsafe extern "C" fn fake_keyboard(
         _implementation: *const c_void,
         _proxy: *mut c_void,
         opcode: u32,
         message: *const c_void,
         args: *const u64,
      ) -> c_int {
         if !IN_SCOPE.with(std::cell::Cell::get) {
            OUT_OF_SCOPE.fetch_add(1, Ordering::Relaxed);
         }
         let words = match opcode {
            3 => 4,
            4 => 5,
            _ => 1,
         };
         // SAFETY: the test passes at least `words` arguments for each opcode.
         let words = (0..words)
            .map(|at| unsafe { args.add(at).cast::<u32>().read() })
            .collect();
         DISPATCHED
            .lock()
            .unwrap()
            .push((opcode, message as usize, words));
         0
      }

      unsafe extern "C" fn fake_poll(_connection: *mut c_void) -> *mut u8 {
         let Some(event) = XCB_QUEUE.lock().unwrap().pop_front() else {
            return ptr::null_mut();
         };
         // SAFETY: a plain allocation of 32 bytes, filled at once.
         unsafe {
            let out = libc::malloc(32).cast::<u8>();
            ptr::copy_nonoverlapping(event.as_ptr(), out, 32);
            out
         }
      }

      unsafe extern "C" fn fake_pending(_display: *mut c_void) -> c_int {
         0
      }

      unsafe extern "C" fn fake_get_input_focus(_connection: *mut c_void) -> c_uint {
         X11_WAKES.fetch_add(1, Ordering::Relaxed);
         9
      }

      unsafe extern "C" fn fake_discard_reply(_connection: *mut c_void, cookie: c_uint) {
         assert_eq!(cookie, 9);
      }

      unsafe extern "C" fn fake_xcb_flush(_connection: *mut c_void) -> c_int {
         1
      }

      /// `wl_proxy_marshal_flags` without its variadic tail, which the
      /// test's one call fills with a single null pointer.
      unsafe extern "C" fn fake_marshal(
         proxy: *mut c_void,
         opcode: u32,
         interface: *const c_void,
         version: u32,
         flags: u32,
         _arg: *mut c_void,
      ) -> *mut c_void {
         assert_eq!(proxy, addr(&WRAPPER_OBJ), "a sync on GPUI's queue");
         assert_eq!((opcode, version, flags), (0, 4, 0), "wl_display.sync");
         assert_eq!(interface, addr(&CALLBACK).cast_const());
         WAYLAND_WAKES.fetch_add(1, Ordering::Relaxed);
         addr(&CALLBACK)
      }

      unsafe extern "C" fn fake_version(_proxy: *mut c_void) -> u32 {
         4
      }

      unsafe extern "C" fn fake_destroy(proxy: *mut c_void) {
         assert_eq!(proxy, addr(&CALLBACK));
         WAKES_DESTROYED.fetch_add(1, Ordering::Relaxed);
      }

      unsafe extern "C" fn fake_display_flush(display: *mut c_void) -> c_int {
         assert_eq!(display, addr(&DISPLAY_OBJ), "the keyboard's display, not Mesa's");
         WAYLAND_FLUSHES.fetch_add(1, Ordering::Relaxed);
         0
      }

      /// `wl_proxy_create_wrapper`, of the display GPUI's keyboard is on.
      unsafe extern "C" fn fake_wrap(display: *mut c_void) -> *mut c_void {
         assert_eq!(display, addr(&DISPLAY_OBJ), "the keyboard's display, not Mesa's");
         addr(&WRAPPER_OBJ)
      }

      /// `wl_proxy_set_queue`: the wake's answer goes on GPUI's queue.
      unsafe extern "C" fn fake_set_queue(proxy: *mut c_void, queue: *mut c_void) {
         assert_eq!(proxy, addr(&WRAPPER_OBJ));
         assert_eq!(queue, addr(&GPUI_QUEUE));
      }

      unsafe extern "C" fn fake_unwrap(proxy: *mut c_void) {
         assert_eq!(proxy, addr(&WRAPPER_OBJ));
      }

      /// `send_key`'s answer as text, as [`UiRefusal`] has no `PartialEq`.
      fn sent(key: &str, ctrl: bool, shift: bool, alt: bool) -> String {
         format!(
            "{:?}",
            send_key(&SentKey {
               key: key.to_owned(),
               ctrl,
               shift,
               alt,
            })
         )
      }

      /// Drives `send_key` through the same detours GPUI's event loops call,
      /// with libxcb and libwayland-client faked at the edges: X11 first,
      /// then Wayland, which takes over once GPUI dispatches on a display.
      /// One test, as both paths share the hooks' statics.
      #[test]
      #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
      #[allow(clippy::too_many_lines, reason = "one ordered walk over shared statics")]
      fn sent_keys_reach_gpui_on_x11_then_wayland() {
         const A: u32 = 30;
         const J: u32 = 36;
         const K: u32 = 37;
         const DOWN: u32 = 108;
         const LOCK: u16 = 1 << 1;

         let _hooks = hooks();
         let connection = addr(&CONNECTION_OBJ);
         fake_xcb();

         assert_eq!(sent("F1", false, false, false), "Err(Invalid)");
         assert_eq!(
            sent("j", false, false, false),
            "Err(Failed)",
            "no X11 event seen yet to copy"
         );

         // A real key press of A, with Caps Lock on, passes through.
         let mut real = [0x5A; 32];
         real[0] = 2;
         real[1] = u8::try_from(A + 8).unwrap();
         real[28..30].copy_from_slice(&LOCK.to_ne_bytes());
         XCB_QUEUE.lock().unwrap().push_back(real);
         // SAFETY: the fake libxcb takes any connection.
         let event = unsafe { poll_detour(connection) };
         // SAFETY: 32 bytes from the fake, freed after.
         assert_eq!(unsafe { *event.add(1) }, real[1]);
         unsafe { libc::free(event.cast()) };

         // A plugin may forward a key it holds itself: sent keys skip filter.
         let held = Shortcut {
            key:   b'J',
            ctrl:  true,
            shift: false,
            alt:   false,
         };
         crate::shortcuts::hold(held);
         assert_eq!(sent("j", true, false, false), "Ok(())");
         assert_eq!(X11_WAKES.load(Ordering::Relaxed), 1);
         // SAFETY: as above; another connection, which no key came in on.
         let other = unsafe { poll_detour(addr(&DISPLAY_OBJ)) };
         assert!(other.is_null(), "sent keys stay on GPUI's connection");
         let mut got = Vec::new();
         for _ in 0..3 {
            // SAFETY: as above.
            let event = unsafe { poll_detour(connection) };
            if event.is_null() {
               break;
            }
            let mut bytes = [0; 32];
            // SAFETY: a 32-byte event this hook handed out, freed after.
            unsafe {
               ptr::copy_nonoverlapping(event, bytes.as_mut_ptr(), 32);
               libc::free(event.cast());
            }
            got.push(bytes);
         }
         crate::shortcuts::release(held);
         assert_eq!(got.len(), 2, "a press and a release, then the real queue");
         for (event, kind) in got.iter().zip([2, 3]) {
            assert_eq!(event[0], kind);
            assert_eq!(u32::from(event[1]), J + 8);
            assert_eq!(
               u16::from_ne_bytes([event[28], event[29]]),
               LOCK | u16::try_from(CONTROL).unwrap()
            );
            assert_eq!(event[2..28], real[2..28], "the real event's windows and time");
         }

         // Wayland: GPUI's keyboard dispatcher, saved as the hook saves it.
         let display = addr(&DISPLAY_OBJ);
         fake_wayland();
         // Each real event comes in on GPUI's queue, in wayland-backend's
         // dispatch.
         let event = |opcode: u32, message: &'static u8, words: &[u32]| {
            GPUI_EVENTS.lock().unwrap().push_back((
               opcode,
               ptr::from_ref(message) as usize,
               words.to_vec(),
            ));
            assert_eq!(backend_dispatch(display), 1);
         };
         assert_eq!(backend_dispatch(display), 0);
         assert_eq!(mesa_dispatch(display), 0);
         event(1, &ENTER_MSG, &[5]);
         assert_eq!(
            sent("Down", false, false, false),
            "Err(Failed)",
            "no wl_keyboard key and modifiers events seen yet"
         );
         assert_eq!(WAYLAND_WAKES.load(Ordering::Relaxed), 0);
         // Caps Lock locked; a real A pressed and released.
         event(4, &MODIFIERS_MSG, &[6, 0, 0, u32::from(LOCK), 0]);
         event(3, &KEY_MSG, &[7, 1000, A, 1]);
         event(3, &KEY_MSG, &[7, 1010, A, 0]);
         assert_eq!(DISPATCHED.lock().unwrap().len(), 4, "real events pass through");
         DISPATCHED.lock().unwrap().clear();
         // Discord's other connection dispatches through the same hooks:
         // the wakes still go to the keyboard's display (task B85).
         assert_eq!(mesa_dispatch(addr(&OTHER_DISPLAY)), 0);

         assert_eq!(sent("Down", false, false, false), "Ok(())");
         assert_eq!(sent("k", true, false, true), "Ok(())");
         assert_eq!(WAYLAND_WAKES.load(Ordering::Relaxed), 2);
         assert_eq!(WAYLAND_FLUSHES.load(Ordering::Relaxed), 2);
         assert_eq!(X11_WAKES.load(Ordering::Relaxed), 1, "Wayland took over");
         assert!(
            DISPATCHED.lock().unwrap().is_empty(),
            "sent keys wait for GPUI's thread"
         );

         // Mesa presents first, dispatching its own queue on GPUI's thread:
         // the sent keys wait for wayland-backend's dispatch of GPUI's queue.
         assert_eq!(mesa_dispatch(display), 0, "not on Mesa's queue");
         // SAFETY: the fake dispatch takes any display.
         assert_eq!(unsafe { dispatch_pending_detour(display) }, 0, "nor the default one");
         assert_eq!(OUT_OF_SCOPE.load(Ordering::Relaxed), 0, "no dispatch outside its scope");
         assert!(DISPATCHED.lock().unwrap().is_empty());
         assert_eq!(WAKES_DESTROYED.load(Ordering::Relaxed), 0, "kept until GPUI's queue runs");
         assert_eq!(backend_dispatch(display), 6);
         assert_eq!(WAKES_DESTROYED.load(Ordering::Relaxed), 2, "each wake, once the keys went");
         assert_eq!(OUT_OF_SCOPE.load(Ordering::Relaxed), 0);
         let key = ptr::from_ref(&KEY_MSG) as usize;
         let modifiers = ptr::from_ref(&MODIFIERS_MSG) as usize;
         let lock = u32::from(LOCK);
         assert_eq!(*DISPATCHED.lock().unwrap(), [
            (3, key, vec![7, 1010, DOWN, 1]),
            (3, key, vec![7, 1010, DOWN, 0]),
            // Ctrl+Alt held around the key, then the real modifiers back.
            (4, modifiers, vec![7, CONTROL | ALT, 0, lock, 0]),
            (3, key, vec![7, 1010, K, 1]),
            (3, key, vec![7, 1010, K, 0]),
            (4, modifiers, vec![7, 0, 0, lock, 0]),
         ]);
         assert_eq!(backend_dispatch(display), 0, "sent once");
         assert_eq!(DISPATCHED.lock().unwrap().len(), 6);
      }
   }
}
