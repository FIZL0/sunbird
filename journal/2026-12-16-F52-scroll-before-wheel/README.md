# F52: scroll-at before the first wheel

## Result

Fixed. `ui.scroll-at` now works from Discord's start, before any mouse wheel. Before, it returned `failed` until a real wheel scrolled the chat. The cause was that it copied that wheel's input (PlatformInput) as its template, to get the input's tag. That tag is a niche value that differs per build.

## What I did

- Chose to read the tag from the binary. The other idea was to keep the learned template per build on disk. That still needs one wheel per Discord build, so a keyboard-only user would hit the problem after each update.
- The tag is found from the window input dispatch (`Window::dispatch_event`, the hooked function). It starts with `mov eax,[rsi]; sub eax,7; mov ecx,0xd; cmovae ecx,eax`. This turns the tag into the variant's index. Index 13 is file_drop, which holds data, so it takes no tag.
- The dispatch then looks up the variant's name in two tables, a byte table of lengths and a pointer table. The names are key_down, key_up, modifiers_changed, mouse_down, mouse_up, mouse_pressure, mouse_move, mouse_exited, scroll, pinch, long_press, touch_drag, back_gesture and file_drop.
- The tag is the sub's immediate (7) plus the index of `scroll` (8), which gives 0xf. This matches what F46 learned from a real wheel.
- New locator `phoenix_sigs::locate::wheel::scroll_tag(ix, dispatch)` in crates/sigs/src/locate/wheel.rs. It is x86-64 Linux only and decodes the sub with iced. sigscan's check lists it as "scroll input tag". On the installed build (discord-phoenix, 414224112 bytes) it printed `ok scroll input tag 0xf`.
- crates/runtime-desktop/src/dispatch.rs reads the tag at install, before the hook overwrites the head. It is cached as "wheel::scroll_tag" and logs "window dispatch: scroll input tag 0xf".
- A scroll now uses a real wheel's template when one was seen. Otherwise it builds the input from the tag. The built input is zeros, with the tag at +0 and the touch phase Moved (1) at +30. `input()` then writes the delta and position, and clears the modifiers.
- With no tag and no wheel seen, it still returns `failed`. If the wheel handlers are not hooked either, it returns not-found-in-this-build.
- When a wheel arrives, the code warns if the template's tag differs from the binary's. A log of the template's bytes was added for the check below, then taken out after the spec review.
- New unit test `a_built_input_holds_the_tag_and_the_scroll`.
- Check: scripts/dev-linux/check-list-hold.sh. `check_dm_list_after_holds` no longer wheels over the chat. It only wheels the DM list, 10 notches.
- New `check_ring_scrolls` counts vimcord's log lines "scrolling the channel list to its" and "cannot scroll the channel list" since `check_list_hold_steps` began. It fails on any refusal or when nothing scrolled the list to its Top (the spec review asked for Top, as the task's check words it).
- The spec review also noted: the sigs files and the press.rs comment are outside the task's file list (kept: the locator belongs in sigs, the comment was wrong now); scroll-at no longer needs the wheel handlers hooked when the tag is known (kept: that is the fix); `g g` and Ctrl-d are not checked again after the holds (not asked by the check).
- Updated the doc comment of `scroll_to_ring` in plugins/vimcord/src/press.rs. It said scroll-at fails before a wheel.

## Findings

- A live Linux wheel input was `0f000000 01000000 00000000 000040c0 00005f43 0000d443 000000000000 01 00`. That is tag 0xf, delta Lines, dy -3, x 223, y 424, six modifier bytes of 0, then 01 at +30 (touch phase Moved) and 00 at +31.
- The built input matches that byte for byte, apart from delta and place.
- This settles F46's open doubt. The touch phase is at +30, not inside the cleared modifier bytes.
- `VIMCORD_CHECK_AREAS=list_hold vimcord-check` passed. It printed "ring scrolls of the DM list: 6 scrolled, 0 refused".
- The first "scrolling the channel list to its Top for its ring" came before the first wheel input of the session. There was no panic.
- Screenshots and the log were deleted afterwards, since they show private chats.

## What failed first

- The first check run stopped silently right after opening a channel. The new count helper used `grep -c`, which exits 1 when it counts none. dev-linux.sh runs with `set -e`, so the script stopped. Fixed with `|| true`.

## Not verified

- Windows and macOS. The dispatch hook is Linux only.
- arm64 Linux. The locator is x86-64 only. It returns an error there, and scroll-at waits for a wheel as before.
- Discord builds other than the installed one. A build that changes the dispatch's head makes the locator miss, and scroll-at falls back to waiting for a wheel.
- That a scroll before any wheel scrolled the DM list. This was seen from the check passing and from the log, not by looking at pictures.
