# T150: the held-key end step reads the ring, not the whole server list

Fixed on 2026-12-28 on this branch (task/T149), in `scripts/dev-linux/check-list-hold.sh` (`git diff main...HEAD`). Found by B185's second run, where the step after a held j failed although the ring had stood still.

## Why it failed

B185's second run failed at `G after the held j: the ring is on the last row already` at load 18 to 25. The ring had stood still 851 ms before release.

`check_hold_at_end` compared a checksum of the whole server-list strip before and after `G`. That strip also holds mention counts, voice icons, NEW marks and the user panel. Any of them can change once, at any time, and `check_strip_learn` only learns what changes within 5 s beforehand, so a one-off change read as a scroll.

## Probe

A temporary probe, not committed: hold j, `G`, hold k, `g g`, in rounds, with the pictures before and after each step compared.

- 10 rounds at load about 2: 60 comparisons, 0 pixels differed.
- 14 rounds at load up to about 28: 84 comparisons, 0 pixels differed.

So `G` moves nothing after a held j that reached the end, and the change in B185's run did not come back. Its pictures were not kept, so what changed then is not known. The best guess is a badge or an icon, inferred, not seen.

## The fix

- `check_strip_ring` finds the ring by its blue frame's left side (x 20 to 23) and compares its place. Its right side is not read, as a badge on the ringed row covers it. The first version read both sides; spec review pointed out the badge, and a test now covers it.
- `check_strip_bands` counts in how many of 14 row-high bands the list changed. 7 or more means the list scrolled under the ring, and the step fails. Fewer is reported as `something else changed` and passes.
- The two pictures are kept as `<step>-strip-end-before.png` and `-after.png` in `SHOT_DIR` on a failure, and when something else changed, so the change can be identified next time.
- `check_hold_key` now records `CHECK_HOLD_RESTED`: whether the ring stood still at release for longer than its longest pause. When it did not rest, the step says the ring was still on its way and does not fail, as `check_hold_key` already judges speed. This is the `g g after the held k` case below.
- Host test: `scripts/dev-linux/check-hold-end-test.sh`, 13 cases, passes.

## Found on the way

The first round of 6 `list_hold` runs was made while the script was still changing. `G` after the held j passed 6 of 6. `g g after the held k` failed in runs 4, 5 and 6, at load 27 to 31. These were not false alarms by pixels: k was let go while the ring was still moving (88 to 146 ms still before release, after pauses of 282 to 377 ms). Run 6's kept picture showed the ring at the same y as the top row, with the list still scrolled partway. The hold ran out of time; it did not stop short.

In the same runs 5 and 6, `check_hold_key`'s own keep-up steps also failed (11 of 12 changes; 6 of 8; 448 ms after release). These are load failures as in T51, and the code for them is unchanged.

Run 1 also failed once at `2: the channels pane (the DM list), for a held j` with the status bar left as it was. I did not look into it, and it did not come back in the 10 later runs.

## Live control

The step passes on the last row. It fails with `moved the ring` from a row short, from the first row, and for `g g` from the middle: 4 of 4 as meant. That control ran with the first version, which read both sides of the ring. It was not repeated on the final version.

## After

Final run: `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check`, 5 runs in a row on the final script. The whole area passed 5 of 5. Loads during the servers holds were about 6, 2, 13 to 16, 28 to 31, and 20. After the held j, `G` left the ring at y 688 to 715 in all five.

The screenshots were deleted; none are committed.

## Not verified

- What changed in B185's run.
- `something else changed` and the `still on its way` message never came up live on the final script; only the host test covered them.
- A new icon appearing in the server list during the step would shift the rows, and could still read as a scroll.
- The live control was not repeated on the final version.
- Colors other than system24, which the check pins.
