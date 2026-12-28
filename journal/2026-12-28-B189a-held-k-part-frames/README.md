# B189a: a held k on a busy machine still goes slowly

## Result

Partly fixed. The task's check passes: over 5 pairs a held k moves 82 messages on average against main's 66, and skips none. Left: the bar was gone after 2 of the 10 holds in those pairs, and after none of main's 9.

## Before the fix

main's code (b7d5656e), `MICROCORD_HOLD_LOOPS=6 taskset -c 0,1 scripts/dev-linux/check-microcord.sh mc_hold`, started at a load of 11.7:

- `FAIL: k held: the cursor moved 58 messages in 2 s (fewer than 60)`, longest gap 165 ms, none skipped.
- Four more runs of main, each started at a load under 12: k 66, 76, 64 and 62; j 83, 86, 51 and 78. None skipped. One had no bar 1.2 s into the hold.

So main is often a little over 60 at these loads, more than B189's journal says.

## Causes

From temporary timed log lines, in a separate worktree and not in this branch.

1. The host cut frames. Rows of one frame come up to 231 ms apart by the system's clock, but at most about 2.6 ms of the drawing thread's own time. The rest is waiting for a processor. The 10 ms FRAME_GAP then took a lone last row for the whole screen.
2. After several nudges with no draw between, two whole frames alike were not taken as the rows on screen for about 560 ms.
3. A redraw of only the last two rows, with no scroll, replaced the whole screen's rows.
4. New rows at the edge counted only from their second frame.
5. vimcord held the row at the edge (hold_row) from where it was before the nudge on its way, and scrolled back up to a page.
6. vimcord sent up to 1.6 pages of scrolls before one was drawn.

Why the bar can be gone after a hold: the last scrolls drew after vimcord's only look, or the host kept newer rows the last frame lacked, waiting for one more frame that never came. The cursor's row then counted as on screen for good.

## The fix so far

- New `draw_clock.rs`: the host's frame rules run on a clock that leaves out the drawing thread's waits for a processor (Linux only; the system's clock elsewhere).
- `nudge_rows.rs`: causes 2 to 4, and the last whole frame counts once nothing draws.
- `cursor.rs`, `cursor_steps.rs`: no hold for 150 ms after a nudge (DRAWS_MS), scrolls on their way count towards the next (OnTheWay), and up to 3 looks after a hold.
- Rows at the edge are deliberately not held back, though the task's idea was to hold part frames back: they were on screen a frame later in every trace.

## After

Final code, 6 loops, 5 pairs in turn with main, each run started at a load of 5 to 11.3. None skipped.

| Pair | main k | new k | main j | new j |
|---|---|---|---|---|
| 1 | 69 | 88 | 85 | 96 |
| 2 | 73 | 72 | 59 | 47, no bar after |
| 3 | 59 | 87 | not run | 73 |
| 4 | 63 | 68 | 95 | 95 |
| 5 | 68 | 95, no bar after | 80 | 96 |

- k on average: 66.4 on main, 82.0 now. A held j is about the same: 79.8 and 81.4.
- Every run still fails "fewer than 9 in 10" key repeats.
- Six more runs with log lines, to catch the lost bar: k 83 to 95, j 77 to 103. The bar was there after all 12 holds, so its cause is not known. One had none 1.2 s into the hold.
- No loops: k 130 and j 130 messages, 71 of 72 repeats each, longest gap 27 ms. PASS.
- mc_tall: PASS.
- mc_click_open: failed once, 1 click of 4 with no bar, right after mc_tall. Alone it passed 3 of 3, and main 3 of 3.

## Tried on the way

- The clock and cause 2 alone were no better than main: k 42, 44 and 64.
- Counting a scroll as drawn by the share of rows that came in: k 52 to 56. It held nudges back too long.

## Spec review

Fixed: `quiet` forgot the last frame though the list had not moved; a scroll back left old scrolls counted as on their way; far-off newer rows could pass for rows at the edge.

Open: `drawing()` goes by time alone, so at a row taller than the nudge a held key may rest up to 150 ms on an idle machine too. mc_tall passes with it, but does not judge speed.

## Not verified

- Why the bar was gone after 2 holds. Follow-up filed.
- mc_hold with MICROCORD_LAG_MS=150.
- The j that once skipped 1 (B189). It was not seen again.
- The person's own account. Discord cannot sign in on this machine (T142).
- Windows and macOS. There the clock is the system's, as before; not compiled here.
