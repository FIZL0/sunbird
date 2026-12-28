# B190: held keys skip messages and move late

## Result

Fixed. The skips happen on main without the trace: 1 of 12 runs of the 16-loop check FAILS with "the cursor moved 25 messages but is 32 up: it skipped some", and 2 of 12 traced runs show messages missing from a look. The "3 more moves after release" seen in B189a1 was not seen again on main in 32 runs, but its likely cause was: repeats of a held key wait in line for the plugin, and a unit test shows that those still waiting run after the key is let go. The fix is in nudge_rows.rs and physical_keys.rs. After it, no run skipped messages and at most 1 move came after release.

## Before the fix

These runs used main's code (f9c37daa). The trace was temporary: it only pushed lines to an in-memory list under a lock of its own, and another thread wrote them out with no lock held. The trace is not in this branch. The command was `MICROCORD_HOLD_LOOPS=<n> taskset -c 0,1 scripts/dev-linux/check-microcord.sh mc_hold`, one run at a time, each started at a load under 12.

- 6 loops, 20 runs: none skipped, and 0 moves after release in every run. Repeats of the held key waited in line for the plugin: up to 6 behind one (run 13, 154 ms late), 4 in run 9.
- 16 loops, 12 runs: the check FAILS in 1 of 12 (run 3): "FAIL: the cursor moved 25 messages but is 32 up: it skipped some". At most 1 move after release. Up to 59 repeats waited in line (1.7 s late). 2 of 12 traces have a look with messages missing in its middle: 25 to 28 then 36 to 45, and 9 to 13 then 17 to 22.
- Unit tests that failed on main's code: `repeats_the_plugin_is_behind_on_do_not_run_after_the_release` (6 presses ran, 2 allowed), `rows_drawn_before_a_held_row_are_not_left_out` and `rows_of_a_frame_a_scroll_cut_are_not_left_out`. The last two replay the two traces and gave the row lists above.

## Causes

1. Skips. Each new run of nudges (`NudgeRows::start` in nudge_rows.rs) forgot every row but those on screen. Under load, rows 29 to 35 were drawn, then a scroll that holds the message cursor's row (not a nudge) ended the run of nudges. The next nudge began a new run, and rows 25 to 28 joined straight onto 36. In the second trace a scroll cut a frame in two (14 to 16, then 17 to 22), and the same happened.
2. Late moves (likely). crates/runtime-desktop/src/physical_keys.rs queued every key repeat for the plugin. When the plugin got no processor time, they piled up, and the ones still waiting run after the key is let go.

## Fix

- nudge_rows.rs: rows drawn in the last 2 s stay known when a run of nudges starts, so rows between are filled in. They are forgotten when the list becomes one with no row in common (maybe another channel). message_cursor.rs notes rows drawn outside a run of nudges too.
- physical_keys.rs (outside the task's listed files, as the cause is there): one key repeat at a time is under way. A repeat that comes meanwhile is taken from Discord and dropped. vimcord makes up for late repeats by the clock (hold_speed.rs). This applies to every plugin that uses `ui.add-shortcut-with-repeats` on Linux. A repeat that a plugin hangs on stops counting after 2 s.
- plugins/vimcord/src/cursor.rs needed no change.

The first version noted rows before `NudgeRows::quiet` looked how long ago the last row was built, so `quiet` never did anything. The spec review found this (test `a_nudges_last_frame_counts_when_the_next_row_draws_long_after`). A `bool::then_some` also built and dropped the guard, which ended the other repeat's run early.

## After

- mc_hold with 6 loops, no trace, 10 runs, 17 holds: none skipped, and 0 moves after release in each. mc_hold still says FAIL for speed (fewer than 9 in 10 key repeats, stand-stills over 100 ms, 4 holds under 60 messages). In 2 of 10 runs it also says no cursor bar 1.2 s into the hold, as on main (3 of 20 there). Not this task.
- mc_hold with 16 loops, in-memory trace, 12 runs (with B193's change too): none skipped, at most 1 move after release, and no look with a gap. k moved 49 messages on average against 32 on main. At most 3 repeats came while one was under way.
- `cargo test -p phoenix-runtime-desktop`: 309 pass.

## Spec review

Three findings, all fixed: `quiet` (above), a hanging plugin, and the drop order of the guards. It also noted that a press still running plus one repeat can both land after release on a very short hold. That was left as it is, since a press and its first repeat are each wanted.

## Not verified

- Windows and macOS. Compiled for Windows, not run. physical_keys.rs is Linux only.
- X11. Unit tests only.
- The "3 more moves after release" on the real client. It never came back on main either, so its fix is shown only by the unit test and the queue length.
- The person's own account.
