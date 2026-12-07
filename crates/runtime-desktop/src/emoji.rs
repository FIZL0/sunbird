//! Phoenix's emoji check, which while a plugin holds an
//! `phoenix.messages.onEmojiPick` handler stops locking emojis that need Nitro
//! in the message box. The picker and autocomplete then insert them like any
//! other, and `onSend` sees them in the message Phoenix posts.

use std::sync::{
   OnceLock,
   atomic::{
      AtomicBool,
      Ordering,
   },
};

use phoenix_hook::image::Image;
use phoenix_sigs::locate;

/// `getEmojiUnavailableReason(&Emoji, &EmojiContext) -> u8`.
type CheckFn = unsafe extern "C" fn(*const u8, *const u8) -> u8;
/// The caller Linux 2.0.100825 inlines the check into: every System V
/// integer argument register, the context in one of them, the same reason
/// back.
type WrapperFn = unsafe extern "C" fn(usize, usize, usize, usize, usize, usize) -> u8;

/// `EmojiContext.intention` for the message box.
const CHAT: u8 = 3;
const PREMIUM_LOCKED: u8 = 2;
const USABLE: u8 = 0xFF;

static UNLOCKED: AtomicBool = AtomicBool::new(false);
static WASM_UNLOCKED: AtomicBool = AtomicBool::new(false);
/// The original check and the context's intention offset.
static CHECK: OnceLock<(CheckFn, usize)> = OnceLock::new();
/// The original wrapper, the context's argument and its intention offset.
static WRAPPER: OnceLock<(WrapperFn, usize, usize)> = OnceLock::new();

/// Hooks the check from [`crate::prepare`], before Discord's threads run.
pub fn install(image: &Image<'static>, ix: &crate::located::LazyIndex<'_>) {
   let found = match crate::located::get("locate::emoji_check", || locate::emoji_check(ix)) {
      Ok(found) => found,
      Err(err) => {
         log::warn!("emoji check: {err}, Nitro-locked emojis stay locked");
         return;
      },
   };
   if found.context != locate::EmojiCheck::CHECK_CONTEXT {
      install_wrapper(image, found);
      return;
   }
   // SAFETY: runs before Discord's threads, and the detour has the check's
   // ABI.
   let trampoline =
      match unsafe { image.hook_entry(found.func, unavailable_reason as *const () as usize) } {
         Ok(trampoline) => trampoline,
         Err(err) => {
            log::warn!("emoji check: {err}");
            return;
         },
      };
   // SAFETY: the trampoline replays the displaced instructions and continues
   // in the check.
   let original = unsafe { std::mem::transmute::<usize, CheckFn>(trampoline) };
   let _ = CHECK.set((original, found.intention));
   log::info!("emoji check: hooked @ {:#x}", found.func);
}

/// Hooks the caller the check is inlined into, which the locator checked
/// takes no stack argument, so forwarding the six argument registers passes
/// all it reads.
fn install_wrapper(image: &Image<'static>, found: locate::EmojiCheck) {
   if found.context >= 6 {
      log::warn!(
         "emoji check: context in argument {}, Nitro-locked emojis stay locked",
         found.context
      );
      return;
   }
   // SAFETY: runs before Discord's threads, and the detour forwards every
   // argument register, all the wrapper takes.
   let trampoline =
      match unsafe { image.hook_entry(found.func, wrapper_reason as *const () as usize) } {
         Ok(trampoline) => trampoline,
         Err(err) => {
            log::warn!("emoji check: {err}");
            return;
         },
      };
   // SAFETY: the trampoline replays the displaced instructions and continues
   // in the wrapper.
   let original = unsafe { std::mem::transmute::<usize, WrapperFn>(trampoline) };
   let _ = WRAPPER.set((original, found.context, found.intention));
   log::info!("emoji check: hooked its caller @ {:#x}", found.func);
}

/// While `on`, emojis Phoenix keeps for Nitro count as usable in the message
/// box. Reactions, statuses and the rest keep Phoenix's answer.
pub fn unlock(on: bool) {
   UNLOCKED.store(on, Ordering::Release);
}

/// [`unlock`] for wasm plugins, which hold it apart from JS ones.
pub fn unlock_wasm(on: bool) {
   WASM_UNLOCKED.store(on, Ordering::Release);
}

extern "C" fn unavailable_reason(emoji: *const u8, context: *const u8) -> u8 {
   // The jump is written just before `CHECK` is set, all before Discord runs.
   let &(original, intention) = CHECK.wait();
   // SAFETY: the trampoline runs the original check with Phoenix's arguments.
   let reason = unsafe { original(emoji, context) };
   // SAFETY: Phoenix passes a live context, and the original just read it.
   unsafe { unlocked_reason(reason, context, intention) }
}

extern "C" fn wrapper_reason(
   arg0: usize,
   arg1: usize,
   arg2: usize,
   arg3: usize,
   arg4: usize,
   arg5: usize,
) -> u8 {
   // The jump is written just before `WRAPPER` is set, all before Discord
   // runs.
   let &(original, at, intention) = WRAPPER.wait();
   // SAFETY: the trampoline runs the original wrapper with every argument
   // register Phoenix set.
   let reason = unsafe { original(arg0, arg1, arg2, arg3, arg4, arg5) };
   let context = [arg0, arg1, arg2, arg3, arg4, arg5][at] as *const u8;
   // SAFETY: Phoenix passes a live context in this argument, and the inlined
   // check read its intention byte before answering.
   unsafe { unlocked_reason(reason, context, intention) }
}

/// `reason`, or usable for a Nitro-locked emoji in the message box while a
/// plugin unlocks them.
///
/// # Safety
///
/// `context` is a live `EmojiContext` with its intention byte at `intention`.
unsafe fn unlocked_reason(reason: u8, context: *const u8, intention: usize) -> u8 {
   let unlocked = UNLOCKED.load(Ordering::Acquire) || WASM_UNLOCKED.load(Ordering::Acquire);
   if reason != PREMIUM_LOCKED || !unlocked {
      return reason;
   }
   // SAFETY: forwarded from the caller.
   if unsafe { *context.add(intention) } == CHAT {
      USABLE
   } else {
      reason
   }
}
