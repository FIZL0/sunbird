# F48: catch a backtrace of Discord's ArenaRef panic

Result: no panic in any run, so no backtrace was caught. B85 (already on main) changed vimcord's g g walk to send its Ups 40 at once every 200 ms and fixed the runtime's wake, after reproducing the panic with steady Ups; the panic did not come back here.

## What I did

Task: rerun `list_hold` at load 50+ with `RUST_BACKTRACE=1` until Discord Phoenix panics ("attempted to dereference an ArenaRef after its Arena was cleared", gpui-pre arena.rs:257, seen after g g in the DM list; R22, B80), to catch a backtrace. Or add a way for vimcord-check to keep the Discord log on a panic.

On 16 cores, 2026-12-11, beside other slots' work:

- Batch 1: `RUST_BACKTRACE=1 VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check` 6 times, with 45 busy loops of mine (`timeout 5400 sh -c 'while :; do :; done'`, pids kept and killed). The 6th was refused: another slot's check held the lock and its Discord was still closing ("Discord Phoenix is running"). 5 real runs, 1-minute load 26-79 (run 1 started at 26 as the loops ramped up and reached 55; the others 55-79).
  - Runs 1, 3 and 4 stopped at 'G in the DM list': the wheel still scrolled the DM list (24435-29811 pixels), the known B80 failure, before the g g from the bottom. Runs 3 and 4 also failed the servers pane holds of j/k (slowness under load; that does not stop the run).
  - Runs 2 and 5 reached "g g in the DM list: the ring goes to Friends" from the last DM, the step that panicked before. Run 5 passed; run 2 failed only the servers pane hold k.
  - No 'panicked' line in any Discord log.
- Batch 2: a scratch area, never committed, in a scratch worktree deleted after. `check_gg_rounds_steps` in check-list-hold.sh: 1, g g, Return, 2 to the DM list, then check_dm_list_start (g g, Return on Friends, 2), then 15 rounds of: G (waits for vimcord's "walked" line), Return on the last DM, 2, g g (waits for "walked"), Return, 2. Run with `RUST_BACKTRACE=1` and 40 busy loops of mine, 4 runs. A first try of this batch was refused 4 times by the same lock race with another slot's check; the script then retried every 20 s while "Discord Phoenix is running".
  - All 4 runs passed: 60 rounds and 124 walks, all logged as ended (g g walks ended about 5 s after the step's wait, G about 0.2 s). 1-minute load was 54-84 at the runs' starts and ends. No panic, no backtrace line.
- A watcher kept Discord's `/proc/<pid>/maps` lines for discord-phoenix and libphoenix during each run, to turn bare backtrace addresses into offsets if a panic came. Not needed.
- Checked the binary: `~/.local/opt/discord-phoenix/bin/discord-phoenix` is stripped (BuildID d63169ef...). It holds std's "run with `RUST_BACKTRACE=1` environment variable to display a backtrace" and the ArenaRef panic text, so a panic would print a backtrace of bare addresses. Sunbird's libphoenix.so frames (dev-fast) would have names.
- vimcord-check already keeps the Discord log at `/tmp/sunbird-vimcord-check.log` until the next check overwrites it, and check_alive prints the first 3 'panicked' lines. Filed T53 (low): vimcord-check launches Discord with `RUST_BACKTRACE=1` and, on a panic, copies the log and Discord's module bases to a kept file. Not done here, since this task's files are journal/** only.
- Privacy: the 9 screenshot folders of my runs were deleted unopened. The Discord logs and maps were kept in the session scratchpad only, and deleted after.

## Findings

- With B85's paced walk: 2 list_hold runs that reached g g from the bottom, plus 60 rounds of G then g g, at load 54-84: no panic.
- Together with R22 (0 of 4 at load 50-94, before B85) and B85's runs, the panic now looks gone with the paced walk. Its cause inside Discord is still unknown.
- At load 50 and up, list_hold mostly stops at the G wheel check (B80) before the risky g g. So it exercises that step only in some runs.

## What tried and failed

- The first batch-2 try was refused 4 times by the same lock race with another slot's check.
- list_hold itself mostly stops at the G wheel check before the risky g g, so it exercises that step only in some runs.

## Not verified

- A backtrace: no panic happened, so none was captured.
- Whether a real held Up key in Discord's DM list (no vimcord) panics.
- Loads above 90.
- X11, macOS and Windows.
- Whether each round's g g really started with the ring on the last DM. The screenshots were not opened; the start is shown only by G's walk ending and Return being sent.
- The shared machine's other slots also ran vimcord-check and busy loops, so the load varied from 54 to 90.
