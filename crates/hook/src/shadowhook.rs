use std::{
   ffi::{
      CStr,
      c_void,
   },
   ptr::{
      self,
      NonNull,
   },
   sync::{
      OnceLock,
      atomic::AtomicPtr,
   },
};

use sunhook_sys::{
   SHADOWHOOK_MODE_UNIQUE,
   shadowhook_get_errno,
   shadowhook_hook_func_addr,
   shadowhook_init,
   shadowhook_to_errmsg,
   shadowhook_unhook,
};

use crate::{
   Error,
   Hook,
};

pub struct ShadowHook {
   stub:     NonNull<c_void>,
   target:   usize,
   original: NonNull<c_void>,
}

// SAFETY: the stub is an opaque token shadowhook accepts from any thread, the
// rest is code.
unsafe impl Send for ShadowHook {}
// SAFETY: see the Send impl.
unsafe impl Sync for ShadowHook {}

fn errmsg(errno: i32) -> String {
   // SAFETY: `shadowhook_to_errmsg` returns a static NUL-terminated string for
   // every errno.
   unsafe { CStr::from_ptr(shadowhook_to_errmsg(errno)) }
      .to_string_lossy()
      .into_owned()
}

/// Gives the signal shadowhook parks threads with a handler that does nothing.
/// After a hook shadowhook restores the action it found, while a thread that
/// missed an earlier hook's wait can still have the signal queued, and the
/// default action would kill the process. Not `SIG_IGN`, which child
/// processes inherit.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn keep_late_park_signals_harmless() {
   use std::mem;

   const extern "C" fn nothing(_signal: libc::c_int) {}

   let signal = libc::SIGRTMAX();
   // SAFETY: all zeroes is a valid sigaction: the default action, no flags and
   // an empty mask.
   let mut action = unsafe { mem::zeroed::<libc::sigaction>() };
   // SAFETY: a null new action only reads the current one into `action`.
   let read = unsafe { libc::sigaction(signal, ptr::null(), &raw mut action) };
   if read != 0 || action.sa_sigaction != libc::SIG_DFL {
      return;
   }
   action.sa_sigaction = nothing as extern "C" fn(libc::c_int) as libc::sighandler_t;
   action.sa_flags = libc::SA_RESTART | libc::SA_ONSTACK;
   // SAFETY: the handler touches nothing, so it may interrupt any code.
   unsafe { libc::sigaction(signal, &raw const action, ptr::null_mut()) };
}

pub fn init() -> Result<(), Error> {
   static INIT: OnceLock<i32> = OnceLock::new();

   let errno = *INIT.get_or_init(|| {
      #[cfg(any(target_os = "linux", target_os = "android"))]
      keep_late_park_signals_harmless();
      // SAFETY: shadowhook serializes init internally.
      unsafe { shadowhook_init(SHADOWHOOK_MODE_UNIQUE, false) }
   });

   if errno == 0 {
      Ok(())
   } else {
      Err(Error::Init {
         backend: "shadowhook",
         message: errmsg(errno),
      })
   }
}

impl ShadowHook {
   /// As [`Hook::attach`], but the original's entry also lands in `slot`
   /// before the jump is written, so a stub that reads it can be the detour.
   ///
   /// # Safety
   ///
   /// As for [`Hook::attach`].
   pub unsafe fn attach_into(
      target: NonNull<c_void>,
      detour: NonNull<c_void>,
      slot: &'static AtomicPtr<c_void>,
   ) -> Result<Self, Error> {
      // SAFETY: forwarded from the caller.
      unsafe { Self::hook(target, detour, slot.as_ptr()) }
   }

   /// # Safety
   ///
   /// As for [`Hook::attach`], and `slot` is writable. Unique mode stores
   /// into it only while hooking.
   unsafe fn hook(
      target: NonNull<c_void>,
      detour: NonNull<c_void>,
      slot: *mut *mut c_void,
   ) -> Result<Self, Error> {
      init()?;
      // SAFETY: forwarded from the caller.
      let stub = unsafe { shadowhook_hook_func_addr(target.as_ptr(), detour.as_ptr(), slot) };
      let attach_error = || {
         Error::Attach {
            backend: "shadowhook",
            target:  target.addr().get(),
            // SAFETY: plain FFI call reading a thread-local errno.
            message: errmsg(unsafe { shadowhook_get_errno() }),
         }
      };
      let stub = NonNull::new(stub).ok_or_else(attach_error)?;
      // SAFETY: the caller's `slot` is readable, and shadowhook filled it.
      let original = NonNull::new(unsafe { slot.read() }).ok_or_else(attach_error)?;
      Ok(Self {
         stub,
         target: target.addr().get(),
         original,
      })
   }
}

impl Hook for ShadowHook {
   unsafe fn attach(target: NonNull<c_void>, detour: NonNull<c_void>) -> Result<Self, Error> {
      let mut original = ptr::null_mut();
      // SAFETY: forwarded from the caller.
      unsafe { Self::hook(target, detour, &raw mut original) }
   }

   fn original(&self) -> NonNull<c_void> {
      self.original
   }

   unsafe fn detach(self) -> Result<(), Error> {
      // SAFETY: the stub came from shadowhook_hook_func_addr and is unhooked
      // once.
      if unsafe { shadowhook_unhook(self.stub.as_ptr()) } == 0 {
         return Ok(());
      }
      Err(Error::Detach {
         backend: "shadowhook",
         target:  self.target,
         // SAFETY: plain FFI call reading a thread-local errno.
         message: errmsg(unsafe { shadowhook_get_errno() }),
      })
   }
}

#[cfg(all(test, any(target_os = "linux", target_os = "android")))]
mod tests {
   use std::{
      hint::black_box,
      mem::MaybeUninit,
   };

   use super::*;

   #[inline(never)]
   const extern "C" fn target(x: u32) -> u32 {
      black_box(x).wrapping_mul(3).wrapping_add(black_box(1))
   }

   const extern "C" fn detour(x: u32) -> u32 {
      black_box(x).wrapping_add(100)
   }

   fn park_action() -> libc::sighandler_t {
      let mut action = MaybeUninit::<libc::sigaction>::uninit();
      // SAFETY: a null new action only reads the current one into `action`.
      let read = unsafe { libc::sigaction(libc::SIGRTMAX(), ptr::null(), action.as_mut_ptr()) };
      assert_eq!(read, 0);
      // SAFETY: sigaction succeeded and filled it.
      unsafe { action.assume_init() }.sa_sigaction
   }

   /// A thread that missed a hook's wait still has the signal queued, and the
   /// default action would kill the process.
   #[test]
   fn a_late_park_signal_never_meets_the_default_action() {
      init().expect("shadowhook init");
      assert_ne!(park_action(), libc::SIG_DFL, "after init");

      let entry = |function: extern "C" fn(u32) -> u32| {
         NonNull::new(function as *mut c_void).expect("a function")
      };
      // SAFETY: both are functions of one signature, and only this test calls
      // them.
      let hook = unsafe { ShadowHook::attach(entry(target), entry(detour)) }.expect("hook");
      assert_eq!(black_box(target as extern "C" fn(u32) -> u32)(1), 101);
      assert_ne!(park_action(), libc::SIG_DFL, "after a hook");

      // SAFETY: no thread is inside the detour.
      unsafe { hook.detach() }.expect("unhook");
      assert_ne!(park_action(), libc::SIG_DFL, "after an unhook");
   }
}
