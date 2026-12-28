# B196: L and u no longer leave the message cursor on a hidden row

## Result

Fixed on Linux, in plugins/vimcord/src/cursor.rs, cursor_steps.rs, and keymap.rs (u and d).

## Before the fix

check-microcord.sh's mc_wheel, with the new check steps added to main's code (502e7cdd, nothing else changed), on Linux, Microcord guest, 1280x800, #long. The check FAILS:

- L as the first key after wheel up 3: 0 px.
- L after wheel up 3, 5, 8, 3, 5, 2: 0, 0, 23, 0, 0, 28 px.
- u, presses 1 to 4: 0 px each.
- Ctrl-u, presses 1 to 4: 26, 0, 0, 15 px.

That run had 4 presses of each key and no fast presses; those were added later. 12 of 15 looks found the cursor on a hidden row. The line it printed: "FAIL: L after wheel up 3 put the cursor where 0 px of its bar show".

## Causes

(a) L took the last row drawn-messages answers, and Then::Stay the nearest or its own row. That row can be hidden behind the message box, as B194 found for k.

(b) For u, the cause is not the one the task names. u and d only sent Page Up and Page Down to Discord and never moved the message cursor, so it stayed off screen.

(c) Seen once while testing the fix (u, press 3, at machine load 9): the wait after a scroll key was a fixed 60 ms. When Discord drew later than that, vimcord still saw the old rows, left the message cursor where it was, and the list then moved away from it.

## Fix

vimcord notes the newest message seen in the channel (NEWEST). It resets on a channel change and is set again by G.

- If the last row drawn is older than the newest message, the list goes on below it. Then L and the scroll keys take the row above the last one (bottom_row and after_scroll in cursor_steps.rs).
- At the newest message, L still takes it.
- When no newer message was seen, L takes the last row and scrolls a nudge down, as j does at the edge. At the channel's end that moves nothing.
- u and d are now the same page scroll as Ctrl-b and Ctrl-f (keymap.rs). This file is outside the task's file list, but the u check needs it. d changed with u so that the pair stays alike.
- The wait after a scroll key now ends when other rows are drawn, 400 ms at most, and looks again until no more come. Each look counts from the message cursor's message before the scroll. When another key moved the message cursor meanwhile, the wait leaves it alone.
- zt, zz and zb keep the cursor on its message.

## After

- mc_wheel PASS twice on the final code, at machine load about 10, and with everything pinned to cores 0 and 1 at machine load about 17: 0 of 22 looks (6 presses each of u and Ctrl-u, and three times u u u, 30 ms apart) found the cursor on a hidden row. Each look had 37 to 48 px of the bar.
- The k part: 0 of 11 wheels left the cursor on a hidden row.
- L at the channel's end took the newest message.
- After the review fixes: 0 of 22 looks and L at the channel's end right again. That run was cut off by its time limit in the k part, at try 5 with no failure; the run before it, on the same plugin code, had 0 of 11 there.
- mc_hold, mc_tall and mc_click_open: PASS before the review fixes, which change only L and a scroll key with no message cursor.
- 235 host tests pass. Two are new: `l_takes_the_last_row_only_at_the_newest_message` and `a_scroll_key_leaves_the_cursor_on_a_row_that_shows`, both in plugins/vimcord/src/cursor_steps_tests.rs.

## Tried and failed

The first version left u as Page Up. u still had 0 px on 4 of 4 presses, while L and Ctrl-u passed. That is why u now pages the way Ctrl-b does.

Waiting for the new rows but counting the second look from where the first had left the message cursor: it passed, but u ended two rows above the bottom, as the first look saw only some of the new rows.

## Found beside it, not fixed here

d (and by its code Ctrl-d) can put the message cursor on a first row that is cut off at the top of the list: 15 px of its bar showed after one of 2 presses. Before this task d left the message cursor off screen. Filed as B197.

## Spec review

Two edge cases it found from the code, both fixed:

- With two rows drawn (a tall message) and newer ones below, L could take a row above that is cut off at the top. It now takes the last row and scrolls a nudge.
- A scroll key with no message cursor yet, in a channel where vimcord saw no newer message, put it on the last row with no nudge. It now nudges as L does.

Looks for these in #tall (messages taller than the screen) were tried and taken out again. After a wheel up of 3, 5 and 12 notches there no bar showed after Ctrl-y or L (0 px), and the same three looks fail on main's vimcord code too. The list showed one tall message, or a tall one and two short ones. The likely cause, not proved: drawn-messages still answers the rows from before the wheel. Filed as its own task.

## Considered, not used

Align the message Bottom after L. At the channel's end it could scroll the list up. This comes from reading list_scroll.rs and was not tried.

## Why B101's check missed it

The check for B101 (cursor_walk's 'k held' lines) only holds k and j, and looks for the bar after the hold. It never presses L, u or Ctrl-u, and it never wheels, so it could not see this. B101 fixed host frames and hold speed under load, a different cause.

## Trade-offs

- Where the last row did show in full with newer messages below, L goes one row higher.
- In a channel opened away from its newest message (at an unread mark), each L can scroll a nudge.

## Not verified

- The two review fixes on the real client: only the two-row one has a host test, and the nudge after a scroll key has none, as #tall fails for the reason above.
- Windows and macOS.
- A real mouse or touchpad. Only the virtual pointer was used.
- A channel opened at an unread mark.
- The newest message being deleted while scrolled to the end by wheel. Until G, L then takes the row above.
- A held u or d (single presses and three fast ones were tried).
