# B89: G in the DM list stops short at load about 45

## Question

vimcord's G in the DM list stopped short of the last DM at a load of about 45 on 16 cores. It was seen once, in T30's run 6, on 2026-12-11.

The walk is 60 steps of 8 Down keys, 30 ms apart (about 1.8 s). Down keys that arrive before Discord draws the rows below the ring go no further than the rows already drawn. They are lost.

## Result

Fix written. The bug was not reproduced on main, so the fix is not proven against it.

- Reproduction on main: 3 runs of `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check release`, headless sway, at load 33 to 37, 55 to 57 and 44. 'G in the DM list' passed in all three (run 2's walk took 1847 ms). Runs 2 and 3 failed other steps: the servers-pane holds, a known load failure (see T30).
- Reported to the runner as `--reproduced no`.
- Fix: after G's 60 fast steps, the walk takes a tail of 40 more steps of 8 Downs, 100 ms apart. A G walk now takes about 5.8 s instead of 1.8 s.
- Fix runs: 8 runs, same command, with the fix built. 'G in the DM list' passed in 7 of them. It fell short once, in run 5, at load 73 to 85. In that run Discord also missed keys in the servers pane (Ctrl-u moved nothing, a held k moved nothing). Runs 6, 7 and 8 passed G in a row, at load 54 to 85. That is the brief's check (3 in a row), at a load above the brief's 45.

## Why this fix

T29 suggested G with g g's batched pace: 40 Downs every 200 ms. That slows the first rows for everyone, at any load.

The tail keeps the fast start. It only adds frames for Discord to draw under load.

T29 judged its batched try on a check bug that it fixed later. So that try showed nothing either way.

## What changed

Files:

- `plugins/vimcord/src/dm_list_walk.rs`: `TAIL_STEPS` (40) and `TAIL_MS` (100). `Pace` gained `tail_steps` and `tail_ms`, plus `all_steps()` and `wait_after(step)`. G's pace has the tail; g g's has none.
- `plugins/vimcord/src/press.rs`: the walk loop runs `all_steps()` steps and waits `wait_after(step)` after each.
- `plugins/vimcord/src/dm_list_walk_tests.rs`: new test `big_g_keeps_stepping_slower_after_its_fast_steps`.

Behaviour:

- Downs on the last row move nothing.
- Any key still stops the walk. Enter opens the row the ring is on. A person who presses Enter early is no worse off than before.
- g g keeps its batched pace, with no tail.
- The log line now says "walked Down: 100 steps in N ms".

Tests: the 6 `dm_list_walk` host tests pass (`cargo test -p vimcord-host-tests dm_list_walk`).

## Fix runs

Same command as the reproduction, with the fix built.

- Run 1, load 32 to 33: the whole check passed. G: the walk ended 3.8 s after the step's wait. The check said "the wheel moved the DM list's rows only 16 pixels: its padding, the end row shows". Walked Down: 100 steps in 5979 and 5821 ms.
- Run 2, load about 47 to 48 during the servers holds, 70 to 73 later: 'G in the DM list' passed (the end row shows). Later steps failed. The servers-pane hold j failed, then "Return after G in the DM list" left the title as it was. The DM opened late. Its title change showed up during the next steps ("g g in the DM list ... changed the window title"). That is Discord being slow at load 60 to 70, not the walk.
- Run 3, load about 5 (the other slots had stopped): passed. Not under load, so it does not count for the fix.

## Fix runs under a held load (runs 4 to 8)

The load was held with busy loops of my own. Other slots' checks and builds added to it, so it often ran above 45.

- Run 4, 42 loops, load 49 to 52: 'G in the DM list' passed ("the end row shows"). The servers-pane hold k failed (a known load failure).
- Run 5, 42 loops, load 73 to 85 (another slot started at the same time): G fell short: "the wheel still scrolled the DM list (26661 pixels moved)". The walk took 6013 ms, so its tail ran in full. At this load Discord missed keys everywhere: the servers-pane holds moved 0 times, and Ctrl-u in the servers pane moved nothing.
- From run 6 on, a holder script (scratchpad, not committed) added or stopped its own loops every 3 s, to keep about 40 to 45 runnable tasks.
- Run 6, load 57 to 59: G passed. The first steps failed (Ctrl+K Return, the servers holds).
- Run 7, load 58 to 85: G passed ("the wheel scrolls the DM list no further: it shows its end"). The servers holds failed.
- Run 8, load 54 to 69: G passed. A later step failed: 'g g in the channels pane' (a server's channel list) logged no end of its walk in 15 s. g g's code is unchanged and the G walk before it had ended, so this is not B89's. Filed as B93.
- In every fix run, "walked Down: 100 steps" took 5.8 to 6.1 s.

## Busy loops

Busy loops were `sh -c 'while :; do :; done'` under `timeout`. Their pids were kept and killed by pid. Load moved with the other slots.

## Not verified

- The bug on main. Not reproduced in 3 runs.
- Whether the tail is enough at load 73 to 85: G fell short once there (run 5). At that load Discord misses other keys too.
- A DM list much longer than this account's.
- Other window sizes.
- macOS and Windows. The walk is Linux only.
- How G feels to a person now. The walk ends about 4 s later. A person can stop it with any key.
- `scripts/dev-linux/check-list-hold.sh` still has a comment that says the walk takes about 1.9 s. That file is not part of this task, so it was left. Its 15 s wait covers the new 5.8 s.

## Review

The spec review found stale "under 2 s" wording on `STEPS` and in the old walk test. Both were fixed (comments and the test's name). It also noted that `press.rs` is outside B89's file list. It was kept, because the tail has no effect without the loop change.

## Privacy

All screenshot folders from my runs were deleted unviewed. None were committed.
