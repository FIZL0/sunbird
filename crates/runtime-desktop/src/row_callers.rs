//! What called a message row's render, for [`crate::message_cursor`] to tell
//! the chat's rows from search results, pins and the inbox, which draw theirs
//! with the same render.

/// How far up to look: this module's and the render detour's own frames, at
/// most two adapters of Discord's, and the function that draws the row.
const MOST: usize = 12;

/// The code addresses the calls above this one return to, nearest first and
/// `0` past the last.
#[cfg(not(windows))]
pub fn callers() -> [usize; MOST] {
   use std::ffi::{
      c_int,
      c_void,
   };

   type Step = unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int;

   unsafe extern "C" {
      fn _Unwind_Backtrace(step: Step, walk: *mut c_void) -> c_int;
      fn _Unwind_GetIP(context: *mut c_void) -> usize;
   }

   const GO_ON: c_int = 0;
   const END: c_int = 5;

   struct Walk {
      found: [usize; MOST],
      len:   usize,
   }

   unsafe extern "C" fn step(context: *mut c_void, walk: *mut c_void) -> c_int {
      // SAFETY: `callers` passes its own `Walk`, which nothing else uses
      // during the walk.
      let walk = unsafe { &mut *walk.cast::<Walk>() };
      let Some(slot) = walk.found.get_mut(walk.len) else {
         return END;
      };
      // SAFETY: the unwinder's live context for this frame.
      *slot = unsafe { _Unwind_GetIP(context) };
      walk.len += 1;
      GO_ON
   }

   let mut walk = Walk {
      found: [0; MOST],
      len:   0,
   };
   // SAFETY: the unwinder only reads the stack and the loaded unwind tables,
   // and calls `step` with the `walk` that outlives it.
   unsafe {
      _Unwind_Backtrace(step, (&raw mut walk).cast());
   }
   walk.found
}

/// As above, from Windows' own walk.
#[cfg(windows)]
pub fn callers() -> [usize; MOST] {
   #[link(name = "kernel32")]
   unsafe extern "system" {
      fn RtlCaptureStackBackTrace(
         skip: u32,
         count: u32,
         found: *mut usize,
         hash: *mut u32,
      ) -> u16;
   }

   let mut found = [0; MOST];
   // SAFETY: `found` holds the `MOST` addresses asked for, and the hash is
   // optional.
   unsafe {
      RtlCaptureStackBackTrace(0, MOST as u32, found.as_mut_ptr(), std::ptr::null_mut());
   }
   found
}

#[cfg(test)]
mod tests {
   use super::*;

   #[inline(never)]
   fn row() -> [usize; MOST] {
      std::hint::black_box(callers())
   }

   #[test]
   fn the_calls_above_are_found() {
      let found = row();
      let start = row as *const () as usize;
      assert!(
         found
            .iter()
            .any(|caller| (start..start + 0x200).contains(caller)),
         "{start:#x} is not in {found:x?}"
      );
   }
}
