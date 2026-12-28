# B194: after a wheel, k puts the message cursor on a row that shows

## Result

Fixed on Linux, cause (a), in plugins/vimcord/src/cursor_steps.rs: a new `nearest_inside`, used by `landing` for a message cursor that was off screen when the key was pressed. Cause (b) was not seen on Linux, so crates/runtime-desktop/src/message_cursor.rs is unchanged.

## Before the fix

check-microcord.sh's mc_wheel, on main's code (04cca7e7), Linux, Microcord guest, 1280x800, #long. `G k k`, a wheel up of N notches with the pointer left in place, then `k`. The check FAILS:

- wheel up 1: bar 48 px (cursor still on screen), 3 of 3
- wheel up 3: no bar, 3 of 3 FAIL
- wheel up 8: 22 to 23 px, 3 of 3 pass
- wheel up 2: 28 px
- wheel up 5: no bar, FAIL

4 of 11 wheels left the cursor on a hidden row. The line it printed: "FAIL: try 2: after wheel up 3, k put the cursor where 0 px of its bar show".

## Cause

k from an off-screen message cursor went on the last row drawn-messages answers. The list goes on 15 px behind the message box (list bottom at y 721 on the screenshot, from Phoenix Unlock's "align" log line, message box top at 706), so the last row can have only its top margin in the list.

## Fix

A k or j from a message cursor below the screen puts it on the second newest row, where two or more rows are drawn. That row ends where the last one begins, so at most 15 px of it are behind the message box. Nothing scrolls. With one row (a message taller than the screen) it goes there as before.

Trade-off: when the last row did show in full, k goes one row further up than before. Chosen in vimcord, not the host, as drawn-messages has no row positions (only the message cursor's own row is measured), and the last row is in the list, so the answer is not wrong.

## After

A wider run with a temporary trace (not in the branch) of 20 wheels up of 1 to 20 notches: 0 of 20 hidden, 38 to 48 px of the bar each time.

Final code, the same check as before the fix: mc_wheel PASS, 0 of 11 wheels left the cursor on a hidden row; 37 to 48 px of the bar show each time.

mc_wheel, mc_tall, mc_click_open and mc_hold also PASS on the version before the spec review, which differed only for a cursor above the screen.

## Spec review

- That version also passed over the first row for a cursor above the screen. Nothing seen called for it, so it was taken out.
- A comment said the chosen row surely shows; it now gives the 15 px.

## Cause (b), not seen on Linux

The trace logged every drawn-messages answer from the k until the cursor landed, with the redraw in between. In all 19 wheels that took the cursor off screen (2 to 20 notches, 6 of them 8 notches) the first answer was the same as every later one. k also redraws all rows before it lands (`look_again`), so it lands on the fresh answer anyway.

## Tests

- `a_k_after_a_wheel_took_the_cursor_off_goes_on_a_row_that_shows` in plugins/vimcord/src/cursor_steps_tests.rs

233 host tests pass.

## Found beside it, not fixed here

L puts the cursor on the same hidden row after a wheel (3 of 3 tries, wheel up 3, 5, 3: no bar), and so does u or Ctrl-u when it pages the cursor off screen (no bar after 3 of 4 presses). Filed as B196.

## Not verified

- Windows (vimcord's keys are off there; cause (b) was seen there by T158 and is left as it is).
- A real mouse or touchpad (virtual pointer only).
- Wheels down that take the cursor off the top: unchanged, k and j go on the first row as before.
- Channels with many short messages in a row by one author: a short row could show only a few px of its bar there (from the measured 15 px).
- macOS.
