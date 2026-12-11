# T30: B83's skipped check, list_hold 3 times in a row under load

## Question

B83 skipped the list_hold check: "list_hold passing 3 times in a row" beside 24 busy loops (load about 27). Discord's arena panic during the DM list `g g` (B85) ended 4 of 6 runs, and other slots kept the load at 20 to 45.

T29 later got 3 in a row at load 28 to 33, with its DM list column fix. T30 runs the check again on today's main.

Load note: the machine has 16 cores. Other slots added load too. The loads below are the ones the check printed during the holds. The loop count "24" was kept, but the total moved with the other slots.

## Result

Partial. Not 3 in a row.

- Run A and runs 1 to 14 of `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check release`, headless sway, 2026-12-11. 13 of them ran keys. Under load, 3 passed (1, 8, 14), never 2 in a row. Run A (load 2) and run 10 (no loops, load 14) passed too, but were not under the brief's load.
- No Discord arena panic in any run. B85's batched `g g` holds.
- The DM list's `G` reached its end in every run at load 35 or less.
- Failures came from the load. Another slot ran its own vimcord-check and builds. It added 6 to 25 to my loops, so the total ran 30 to 50, not 27.

## What I did

- Busy loops: first `sh -c 'while :; do :; done'` x24, pids kept and killed after. Then a load holder (a scratchpad script, not committed). It adds or stops its own loops every 3 s to keep about 28 runnable tasks (then 24). It counts the other slots' tasks from procs_running in /proc/stat. The load average still read higher than the target.
- One change in `scripts/dev-linux/check-list-hold.sh`. `check_list_pair` (the two pictures a second apart, taken before and after a list jump) takes the pair again. It takes at most 4 pairs, while the two differ on CHECK_RING_PIXELS (1000) pixels or more. It says so: "the list still changed N pixels in a second: the pictures again". There is a new helper, `check_list_differ` (magick compare -metric AE, same 8% fuzz).
- Why: in run 3 at load 50, 'G in the DM list' failed with "changed 932 pixels outside what changes by itself (at least 1000): no ring moved". The ring had reached the end. The wheel check right after said the list shows its end, and Return opened the last DM. The pairs caught the list still drawing. Its move was counted as "changes by itself" and left out. A timer digit changes about 100 pixels, so it never retakes.
- Offline test of `check_list_pair` with a fake grim (scratchpad, not committed): a steady pair and a 36-pixel change take 1 pair. A pair still drawing once takes 2. Drawing in all pairs stops at 4 and compares as it is.

- Commands: `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check release` for each run. Runs 10 to 14 also set `VIMCORD_CHECK_SETTLE=20`.
- The `check_list_pair` change is commit 2b09246, made before run 4; runs 4 to 14 used it.

## Findings

- The servers-pane holds failed in 6 runs (2, 3, 4, 5, 9 and, with every other step, 13), all at a load of 34 to 50, and passed in runs 1, 8 and 14 (load 28 to 46). When they failed, Discord's ring stood still 600 to 1260 ms while a key was held. T29 saw the same at load 40. Their bound assumes a lower load.
- The retake is a change to the check made partway through the series (before run 4), so runs 1 to 3 and 4 to 14 ran slightly different checks. It is in T30's files, and it makes a step that failed under load wait for the list instead. A list with an animated avatar or badge larger than 1000 pixels would take all 4 pairs (about 6 s more per jump step); in the 9 runs with the retake that ran keys, it ran only once.
- The DM list `G` fell short only at load 45 to 50. Its walk (60 steps of 8 Downs, 30 ms apart) ran out before Discord drew the rows below the ring. This is B83's own failure, real at that load. Filed as B89.
- With other slots running checks and builds, a load of exactly 27 could not be held. Other slots' tasks went from 6 to 25.
- Failed runs by load: 2, 3, 4, 5 and 6 at load 45 to 50. Runs 7 (30 to 34), 9 (31 to 36) and 13 (34 to 38) failed at lower load. Run 1 passed at load 32 to 33 with the same 24 loops.
- The retake ran once, in run 14. Its step passed. Without a run where the same retake fails, I cannot say whether it changed the result.

## Results

Load is what the check printed during the holds. Runs are numbered in order: run A and runs 1 to 14, of which 13 ran keys.

- Run A, no loops, load 2: passed (also T50's run).
- Run 1, 24 loops, before the fix, load 32 to 33: passed.
- Run 2, 24 loops, before the fix, load 48 to 50: failed both servers-pane holds (8 changes in 14 polls, at least 10).
- Run 3, 24 loops, before the fix, load 48 to 50: failed both servers holds and 'G in the DM list' with 932 pixels. This is the case the fix covers.
- Run 4, 24 loops, with the fix, load 47: failed 'hold j in the servers pane' (5 changes, a 1264 ms stand-still).
- Run 5, 24 loops, with the fix, load 46: failed 'hold j in the servers pane' (7 of 14 polls).
- Run 6, 24 loops, with the fix, load 45 to 47: failed 'G in the DM list': "the wheel still scrolled the DM list (29466 pixels moved, more than its 24 pixels of padding)". The ring was on a DM with many rows below it. Filed as B89.
- Load held at about 28. Run 7, load 30 to 34: failed the first step, 'open a channel (Ctrl+K Return)'. The quick switcher was not open within 800 ms. Every list_hold step after it passed. Filed as T61.
- Run 8, load 28 to 31: passed.
- Run 9, load 31 to 36: failed 'hold k in the servers pane' (7 changes, a 598 ms stand-still).
- Load held at about 24, with VIMCORD_CHECK_SETTLE=20:
  - Run 10 had no loops, by a bug in my holder script (load 14). It passed, and is not counted.
  - Runs 11 and 12 never started. Another slot's check Discord was running.
  - Run 13, load 34 to 38: failed every key from the first. No key had any effect. The screenshots were deleted before I looked, so the cause is unknown.
  - Run 14, load 36 to 46: passed, with the retake once. The retake ran in the last run, before Ctrl-u in the channels pane: "the list still changed 20798 pixels in a second: the pictures again". The step passed (3350 pixels).

## Filed

- B89: G in the DM list stops short at load about 45.
- T61: vimcord-check's first step, Ctrl+K Return, fails at load about 30.

## Not verified

- 3 runs in a row at load about 27. Not reached, for the reasons above. Next idea: run the series when no other slot runs a check or build, or give the servers holds a bound that scales with the load.
- Run 13's all-keys failure. Cause unknown; its screenshots were deleted unviewed.
- The retake on the exact 932-pixel case. That case did not come again. The retake ran once, on another step.
- Linux headless sway at 1280x800, and this account only.
- Privacy: the two kept DM list wheel pictures of the B89 run were looked at only as blurred crops and deleted. Discord Phoenix was not running beforehand. Other slots' check Discords were waited for, never closed. No picture was committed.
