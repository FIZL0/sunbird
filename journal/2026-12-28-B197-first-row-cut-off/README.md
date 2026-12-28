# B197: the first row cut off no longer takes the message cursor

## Result

Fixed on Linux, in plugins/vimcord/src/cursor.rs, cursor_steps.rs, and cursor_steps_tests.rs. The check is in scripts/microcord/wheel.sh.

## Before the fix

This branch with B198's host fix; the code that picks the row after d was still main's. check-microcord.sh's mc_wheel FAILS, as on main. In #long, after G k k and 4 Ctrl-u:

- d, press 1: 15 px.
- Ctrl-f, press 1: 15 px.
- d again, press 1: 15 px.

The other 12 looks showed 18 to 48 px. "FAIL: d, press 1 after 4 Ctrl-u, put the cursor where 15 px of its bar show".

## Cause

after_scroll took the first row drawn for a message cursor above the screen, or kept it on the first row, though the list can cut that row off.

## Fix

vimcord notes the oldest message seen in the channel (OLDEST), as B196 does for the newest (NEWEST). It resets on a channel change and is set again by gg.

Where the first row is newer than OLDEST, the channel goes on above it, and the scroll keys take the second row (top_row). With one or two rows drawn, or at the oldest message, the first row stays.

Tests: a_scroll_key_leaves_the_cursor_on_a_row_that_shows is extended. Its old line, which expected the first row, is changed.

## After

- mc_wheel PASS twice, the second time on the final code: 0 of 15 looks after d, Ctrl-d and Ctrl-f found the message cursor on a hidden row; in the run before, each of those looks had 48 px of the bar.
- At the channel's top the oldest message kept the message cursor, 3 of 3 tries in each run.
- The looks of B194, B196 and B198 still pass. For mc_click_open, mc_tall and mc_hold, and a crash seen once, see B198's journal.
- 235 host tests pass.

## Trade-offs

- Where the first row did show whole, the message cursor sits one row lower.
- OLDEST is the oldest message seen, not the channel's oldest: vimcord cannot ask for that. After a mouse wheel up to messages it has not seen, H and then a small scroll down (Ctrl-e) can leave the message cursor on a first row cut off, as before this task. From the spec review's reading, not tried.

## Tried and failed

The check at the channel's top first pressed gg once. One of 2 runs ended 25 up, not 28. The screenshot shows the message cursor had been on the 4th oldest message before Ctrl-u, which top_row can never pick. gg's fixed 150 ms wait ended while the list still glided. That code is main's; filed as B200. The check presses gg twice.

## Found beside it, not fixed here

j after a wheel down lands on a first row cut off at the top: 13 px after wheel down 3. Filed as B201.

## Not verified

- Windows and macOS: the same plugin code, not run in the Windows VM.
- A real mouse.
- Two tall rows on screen after d (host test only).
- The oldest message deleted while the list is elsewhere. Until gg, the second row is taken at the top.
