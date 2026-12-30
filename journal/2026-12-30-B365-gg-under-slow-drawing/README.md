# B365: gg waits for a slow Discord to draw, so the message cursor reaches the oldest message

## Result

Fixed on Linux, in plugins/vimcord/src/cursor.rs. With Discord's drawing slowed, mc_ends missed 8 of 30 gg on main and 0 of 30 with the fix. mc_wheel PASS with MICROCORD_HOLD_LOOPS=4, its gg step right 3 of 3, but main passes that too, so it only guards. vimcord's host tests: 238 pass.

Two rarer misses under heavier load have other causes and are filed: B365a (gg becomes a plain Page Up) and B365b (Ctrl-u after gg).

## Before the fix

Plugin code on main, Linux, Microcord guest, with a temporary area (gg, Ctrl-u, Ctrl-e, j, 8 rounds), Discord's main thread pinned to one processor with N busy loops:

- 8 loops: 0 of 8 missed.
- 20 loops: FAIL, 1 of 8 missed (20 up, not 28).
- 40 loops: FAIL, 3 of 8 missed (23, 26 and 6 up).

The 20 up and 23 up tries show the cause in the trace. The 26 and 6 up have other causes, not fixed here (see Not verified).

Not reproduced: mc_ends and the gg sequence with MICROCORD_HOLD_LOOPS=4 under `taskset -c 0,1` (0 of 26 gg missed), and four mc_wheel sequences up to the gg step, side by side (12 of 12 right). Loops on any processor leave Discord's main thread an idle one, so the check pins them to one.

Permanent check on main, before the fix: `MICROCORD_HOLD_LOOPS=30 scripts/dev-linux/check-microcord.sh mc_ends`, three guests side by side, four processors each:

- 20 loops: FAILS on main, "FAIL: gg, try 4: the key after it is 25 messages up, not 28", 2 of 10 gg missed.
- 30 loops: FAILS on main, 2 of 10 and 4 of 10 gg missed (25 up, once 8).
- 4 loops: PASS on main, 0 of 10. The task's own check, at 4 loops, does not show the bug.
- G: 0 of 10 missed in each.

## Cause

From a temporary trace in cursor.rs (since removed): gg's first look comes after 150 ms, the next after at most 400 ms with no new rows. When Discord's main thread is slow, both still find the rows from before gg. gg put the message cursor on the old first row (Tall 26 in #tall), and its wait ended before the list drew its top. Then Ctrl-u took the message cursor to the second to last row on screen (Tall 5), and j to Tall 6: 24 up, the number B201 saw.

The same happens one step later: gg's jump can stop one or two messages short (B200), and the page scroll sent after it then took over 400 ms to draw. The wait had ended, so j was 26 or 27 up.

That B201's own misses had this cause is an inference: the arithmetic fits, but no trace of those runs exists.

## Fix

In plugins/vimcord/src/cursor.rs, gg remembers the rows on screen when pressed. While they are unchanged, it only looks again and uses up none of its two page scrolls. After a page scroll it looks on too. All of it ends 5 s after the press. Rows that come later than 400 ms after a page scroll move only the message cursor and scroll no further, as they may be a wheel's. A frame that misses the first rows (seen in the trace) no longer ends the wait either.

mc_ends and mc_wheel's "gg, Ctrl-u, Ctrl-e, then j" step pin Discord's main thread and the loops to one processor (mc_draw_slow in scripts/microcord/wheel.sh), and mc_ends then waits 4 s after gg or G, not 2.

## After

The same command and loads as on main:

- 20 loops: PASS, 0 of 10 gg and 0 of 10 G missed.
- 30 loops: PASS twice, 0 of 10 gg and 0 of 10 G missed each time.
- Again after the review's fixes (check and comments only): PASS at 0, 4 and 30 loops, 0 of 10 gg and 0 of 10 G missed each. mc_wheel was not run again after those.

## Tried, not enough

- Only waiting while the rows are unchanged: the temporary area went to 0 of 24 missed at 8, 20 and 21 loops, but 2 of 8 at 40, where Ctrl-u came before the list had drawn. mc_ends still missed 4 of 30. A trace of three more runs (5 of 30 missed) showed the late page scroll in two of them; in the other three the top had not drawn 4 s after the key (B365a).
- One round of after runs tested nothing: the code did not compile. It was built first from then on.

## Why B200's check missed it

mc_ends ran 4 loops on two processors, which hardly slows Discord's drawing, so gg's jump was drawn before the second look. B200's journal names a stall over 400 ms as a known gap.

## Why B101's check missed it

It only holds k and j and never presses gg.

## Not verified

- Windows and macOS (same plugin code).
- A key pressed after gg, before the list drew its jump, still acts from the old rows.
- That B365a is gone: the last runs did not show it, but nothing here changes its cause.
- A wheel or another key within 5 s after gg: read in code, not tried on the client. gg pressed at the top already keeps its two page scrolls for those 5 s, as an undrawn list looks the same, so older messages that load then can be scrolled into.
- A long channel where Discord loads older messages slowly after gg.
- rustfmt and shellcheck not run.
