# B193: after a wheel, the rows on screen are all of them

## Result

Fixed in crates/runtime-desktop/src/message_cursor.rs only. Found by R113 (journal/2026-12-28-R113-wheel-drawn-rows): after a mouse wheel scroll, drawn-messages answered 1 row, so vimcord's next j or k worked from that row. After the fix, the check gets 9 to 11 rows after each wheel, and k puts the message cursor on a message on screen.

## Before the fix

These runs used main's code (f9c37daa), in check-microcord.sh's guest (Linux, 1280x800, #long). The virtual pointer was left in place 6 s after the wheel, then k. The first answer after the wheel came from a temporary in-memory trace, not in this branch. The check FAILS on main:

- wheelup 3: 1 row
- wheelup 1: 1 row
- wheelup 8: 1 row
- wheelup 25: 1 row
- wheel (down) 2 and 1 at the newest message, where nothing scrolls: 9

## Cause

In `Frames::finish` (crates/runtime-desktop/src/message_cursor.rs), a frame whose rows were all new replaced the rows on screen, even when it held one row. A wheel tells the host nothing beforehand, and GPUI draws only the rows it brings in.

## Fix

- A row that was not on screen has every row drawn again. This is the existing shared redraw, at most one per 100 ms, and at most 3 times per row in 5 s while the rows on screen stay the same. In the traces, Discord then draws whole frames for the rest of the wheel.
- A frame with new rows that is at most half as many as on screen, or misses one between its own, waits for that whole frame. It counts when two or more rows are drawn the same twice in a row (few tall messages), or when no row on screen drew for 250 ms (another channel with one message).
- Just after a wheel (250 ms), most of the rows drawn the same twice in a row are the rows on screen: the last frames of a wheel take a row off and bring none in.
- After a page scroll or a shown message cursor, a smaller frame with a new row counts too when it holds more than half as many rows as before.

Costs and changes:

- While a wheel moves the list, the whole window is redrawn up to 10 times a second when a plugin uses drawn-messages or a message cursor.
- A switch to a channel of one message counts after 250 ms. Before, it counted at once. vimcord waits for the new channel's rows anyway.
- The assertion with one row in the test `rows_that_were_not_on_screen_replace_them` moved to a new test, `a_channel_of_one_message_replaces_them_once_nothing_else_draws`.

## After

Same check, new code: wheelup 3: 11, wheel 2: 9, wheelup 1: 10, wheel 1: 9, wheelup 8: 10, wheelup 25: 10. Compared with the screenshot after wheelup 8: messages 127 to 136 are on screen, 10 rows, and k put the message cursor on 136, the bottom one.

In #tall: wheelup 3: 5, wheelup 6: 2 (screenshot: one message taller than the screen), wheelup 12: 5.

From #long to the DM with one message: 1 row, and k puts the message cursor on it (screenshot).

`cargo test -p phoenix-runtime-desktop`: 316 pass, with 7 new tests for this.

Other checks on the final code, no trace:

- mc_click_open, mc_tall and mc_hold (no busy loops): all PASS. The k and the j of mc_hold each moved 130 messages, with 0 moves after release.
- mc_hold with 6 busy loops on cores 0,1 (B190's check), 5 runs, 10 holds: none skipped, 0 moves after release.

## Spec review

Two findings, each fixed with a test that failed first:

- After three wheels to and fro, one row could be taken again (`a_wheel_to_and_fro_never_leaves_one_row`).
- Animated rows drawn twice took the others off (`animated_rows_drawn_twice_leave_the_others_on_screen`).

Kept as is: the 250 ms for a one-message channel, and the redraws.

## Not verified

- Windows. T145 saw it there; the same code compiles for Windows, not run: filed as T158, for the Windows VM. macOS not run.
- A real mouse or touchpad. Virtual pointer only.
- How the redraws feel on a slow machine.
- A row pushed off by a wheel's last frames more than 250 ms after the last row came in stays counted until the next redraw (from reading, not seen).
- The person's own account.
