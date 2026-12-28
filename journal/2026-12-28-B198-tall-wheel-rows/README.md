# B198: after a wheel, the rows on screen are answered again

## Result

Fixed on Linux. Files: crates/runtime-desktop/src/message_cursor.rs, crates/runtime-desktop/src/wheel.rs (outside the task's file list, one call: it holds the hook on the message list's wheel handler), plugins/vimcord/src/cursor.rs, and scripts/microcord/wheel.sh.

## Before the fix

main's code, plus the new looks and a temporary trace of the rows, on Linux, Microcord guest, 1280x800. check-microcord.sh's mc_wheel FAILS on main. In #tall:

- Ctrl-y as the first key after wheel up 3: 0 px.
- L after G and wheel up 5: 0 px. After wheel up 8: 48 px. After wheel up 12: 0 px.

"FAIL: L in #tall after wheel up 5 put the cursor where 0 px of its bar show". 3 of 4 looks hidden.

What drawn-messages answered at the L (rows numbered by age: 14 is the 80-line message, 18 the newest):

- After wheel up 3 and 5: it answered 14 to 18, but only 14 was on screen (screenshot).
- After wheel up 12: it answered 9 to 13, on screen 9 to 12, with 12 behind the message box.

## Causes

(a) A wheel inside a message taller than the screen brings no row in. Only that row is drawn again, alone. That looks like a hover or an animation, so the host kept the old rows.

(b) The wheel's last frame took row 13 off and was drawn once. The rule from B193 needs the same rows drawn twice in a row.

(c) Found after (a) and (b) were fixed: Ctrl-y as the first key in #tall, after keys in #long, still gave 0 px. vimcord's wait after a scroll key held the message cursor's message of the channel before. When rows() dropped that message for the new channel, the wait took it for another key's move and put no message cursor.

The task's guess (stale rows) was right for (a) and (b). That L does not look again was not the cause.

## Fix

The hook on the list's wheel handler (already there for wheel-line-height, on Linux x86-64) now tells message_cursor.rs of each wheel. 300 ms after the last wheel, and once more 300 ms later, every row is drawn again, and the biggest frame counts. The list's glide took 450 ms in the trace. A key's scroll ends this.

For (c), a scroll key pressed before the new channel drew starts its wait with no message cursor, not with the one of the channel before.

L and a scroll key no longer scroll a nudge when only one row is on screen: the row fills the screen.

Tests: three new in message_cursor.rs: `a_wheel_inside_a_tall_message_leaves_it_alone_on_screen`, `a_wheels_last_frame_drawn_once_is_the_rows_on_screen`, and `a_wheel_that_moves_nothing_leaves_the_rows_on_screen`. (c) has no host test, as cursor.rs calls the host; the check covers it.

## After

- mc_wheel PASS twice with B197's fix included: at machine load about 40, and on the final code, after the review fix, at load about 14. In #tall, 0 of 4 looks found the message cursor on a hidden row: 599 px of the bar after Ctrl-y and after L with wheel up 5 (the tall message fills the screen), 48 px after wheel up 8 and 12.
- The older looks still pass: 0 of 22 after L, u and Ctrl-u, 0 of 11 after k.
- mc_click_open (twice), mc_tall and mc_hold PASS on the build before the review fix, which changes only a scroll key pressed before a new channel drew. In the run before that one Discord crashed at the start of mc_click_open, 13 s after the last wheel, on machine load about 40, and so all three failed there. The core dump shows a key vimcord sent being handed to the keyboard (dispatch_sent in shortcuts.rs), code this branch does not change. That it has nothing to do with this fix is likely, not proved. Filed as B202.
- phoenix-runtime-desktop's message_cursor tests: 37 pass. vimcord's host tests: 235 pass.

## Why B193's check missed it

The check for B193 read how many rows came back after wheels in #tall. It took "wheelup 3: 5" and "wheelup 12: 5" as right. 5 was the stale answer in both; 1 and 4 were on screen. Only wheelup 6 was compared with a screenshot, and the message cursor's bar was looked for only in #long and a DM.

## Tried and failed

With (a) and (b) fixed and #tall opened before #long, L as the first key in #long did nothing. That is a different, older bug: H, M and L give up on the first look after a channel change. Filed as B199. The #tall looks now run after B196's.

The first fix for (c) changed the wait when the new channel drew. The spec review saw that a scroll key pressed in the channel before, just ahead of the switch, would then put a message cursor in the new one. Now only a key pressed after the switch does.

## Trade-offs

- Two more whole redraws after each wheel, and only when a plugin uses drawn-messages or a message cursor.
- A key within about 0.3 to 0.9 s after a wheel can still see the old rows.

## Not verified

- Windows and macOS. The wheel handler is not hooked there, so (a) and (b) likely remain. Filed as B203, with the check in the Windows VM. Correction: B198 was ticked with a by-hand check for this whose reason, no Windows client on this machine, is wrong. T158 used the Windows VM; it was not run here, and no person needs to try it.
- A real mouse or touchpad. Only the virtual pointer was used.
- How the redraws feel on a slow machine.
- A key pressed sooner than 3 s after the wheel.
- A wheel of one notch in #tall. An older journal (R17b) saw one notch of the virtual pointer not reach the hooked handler.
