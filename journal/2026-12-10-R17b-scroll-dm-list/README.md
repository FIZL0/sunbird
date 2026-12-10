# R17b: scrolling Discord's DM list from the runtime

Result: partial. A wheel handler call with a remembered `this` is not a way to scroll the DM list: it crashed Discord. The better lead (dispatch a wheel event to the window) is not tried yet and is filed as a follow-up. B79 cannot build on anything found here yet.

## What I did

Temporary probe in `wheel.rs` (reverted; not in this branch) plus a probe step area, kept as `probe-check-r17b.sh` beside this file. Headless sway, `vimcord-check`, one account, dev-fast build, 5 runs.

1. Logged `this`, `window`, `app`, `phase` and the 28-byte event of both hooked handlers.
2. Fired a synthetic call: the handler's trampoline with a remembered `this`, the event bytes copied from the last real event of that `this`, only the y lines changed.

## Findings

- **The DM list does not use `wheel_glide` on this Linux build.** `wheel::wheel` finds both (`glide` is `Some`, and the `wheel line height: hooked` line prints it), but a 3-notch wheel over the DM list never called the glide detour (0 of 733 logged calls). Every call came through the message-list handler (`virtual_list/scroll.rs`, `Wheel::list`). So the lead "the DM list's wheel_glide handler" is a dead end here. The hooked `list` handler (named the message list's by the locator) is the one called for a DM-list wheel; I did not show that it is what moves the DM list. The list's own state or scroll handle was not looked at. The probe script needs the reverted `wheel.rs` probe to run, and has a path of this machine: it is a record, not a check.
- **One real wheel event calls the `list` handler many times.** Each hit-tested virtual list has its own `this`, each called twice (phase 1, then phase 0). Over the DM list one event gave 3 or 4 distinct `this` values. Some stay the same from one event to the next; others change.
- **`window` and `app` are stable.** All 733 calls had the same `window` and `app` pointer. So a plugin-side caller could keep them.
- **The event.** `ScrollWheelEvent` is 0x1C bytes: u32 tag (1 = lines), x f32, y f32, position x f32, position y f32 (window px, e.g. 223.0, 424.0 for the DM list), modifiers, touch phase. One notch is 3 lines (`y = 3.0` or `-3.0`; I did not pin down which sign is down).
- **Replaying a remembered `this` crashed Discord.** I called `list(this_from_an_earlier_event, copy_of_its_event, phase, window, app)` from inside another handler's detour. Discord took `fatal signal 11 (SIGSEGV) on thread main`, and every screenshot after it was one frozen frame (same checksum). The call was made after that `this`'s own event had finished, from another `this`'s call. Likely cause: a `this` not alive then (some of them differ per event), but I did not separate that from the call context. The `this` values that stayed the same across events were never replayed on their own. Only the first candidate fired; the later ones ran after the crash, so no replay was seen to scroll the list. The probe's checksums (top/real/fire) are in the probe script's output only for that one run.
- **What did scroll was only real wheel input** (the virtual pointer). One virtual-pointer notch (`wheel 1`) produced no handler call at all; `wheel 3` did. That is the check scripts' habit too.

## Not tried (the follow-up)

Calling GPUI's window-level input dispatch (the function that takes a `PlatformInput::ScrollWheel`, hit-tests it against the window and calls the right handlers with their own live `this`). It needs only `window` and `app`, which are stable, and it avoids guessing which `this` is the DM list's. Its locator is not written; the probe has the arguments' shape (`window`, `app`, event position in px). Filed as R20.

## Can B79 build on it?

Not yet. Neither the glide handler nor a replayed `list` handler is usable. B79 can build on R20 if that finds the dispatch call and a synthetic `ScrollWheelEvent` at the DM list's position scrolls it. Otherwise B79 stays with R17a (focus a drawn DM row).

## Not verified

- A synthetic event through the window's dispatch: not tried (no locator for it yet; it needs reversing in the 515 MB binary, which did not fit this task).
- Whether the crash is from a stale `this` or from calling from inside another handler's frame: I did not separate the two.
- Whether the DM list ever uses `wheel_glide` (other zoom, other platforms, Windows/macOS): only Linux at 1280x800 here.
- The DM list was not found to be a single `this`; I could not tell which of the 3 or 4 is the list's own.
