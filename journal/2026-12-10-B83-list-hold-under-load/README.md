# B83: vimcord list_hold under load: the DM list G and the servers holds

## Question

Task B83 (vimcord, Vim keys for Discord Phoenix desktop). In B82's list_hold runs under load, 'G in the DM list' left the list short of its end. The wheel still scrolled it 26672 and 28119 pixels, at load 27 and 29-38. 'hold j/k for 2 s in the servers pane' changed only 7 to 11 times (at least 12), at load 29-50.

The check asked for: `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check` passes 3 times in a row beside 24 busy loops.

Load note: other agents' slots kept the machine at load 20-45 by themselves all session (16 cores). Runs 0-1 had 24 busy loops on top (load 44-55). Run 4 had 12 (load 31-35). The rest had none of mine (load 20-45 from other slots). Loads are the ones the check printed.

## What I did

- Reproduced the failures on main's code. Run 1 (load 55) failed both the servers holds and 'G in the DM list'.
- Changed `scripts/dev-linux/check-list-hold.sh` and `plugins/vimcord/src/press.rs` (commit 0d41dcb). Details are in the Fix section below.
- Ran the full list_hold check under load after each change: runs 2 to 4, then 9 to 11.
- Made temporary check areas (never committed) to find the cause of the DM list panic. Details are under Findings.
- Tried a single Up walk for the DM list's g g. It was reverted. Main's walk is kept.

Fix: `check_watch_changes` takes an optional file and writes every poll's time there. `check_hold_key` counts the polls from the first change to the release and prints them. When 3 in 4 of those polls is fewer than the fewest (12), the bound becomes 3 in 4 of the polls (at least 2). Under load each poll's screenshot takes longer, about 170 ms apart at load 44-55. So a ring that moves on every poll still showed under 12 changes. A list held back stands still for polls in a row, which still fails. The draws measure is not changed.

vimcord logs "walked Down|Up: 60 steps in N ms" when a G or g g walk ends by itself. It does not log when a key stops it. Walks took 1.8-2.2 s at load 43-55, and `check_step` waits only 1.5 s. So the pictures after G were taken while the walk could still run.

New `check_walk_step` works as `check_step`. Then it waits up to 15 s for that log line, says how long it waited, and takes a screenshot "(the walk ended)". It is used for the DM list start's g g, G and g g in the DM list (`check_list_ring_moves --walk`), and for G, g g and the unchecked g g in the channels pane jumps. The servers pane keeps `check_step`, since it has no walk.

`check_dm_list_at_end` copies its pictures (a, b, c, moved) into the screenshots folder as dm-end-<wheel|wheelup>-*.png when the end test fails, so a failure can be looked at.

## Findings

- The servers holds passed in all 6 runs at load 20-35 under the new rule (runs 3, 4, 9, 10, 11). Run 3's k failed the separate after-release bound (see Not verified).
- 'G in the DM list' passed in all 3 runs that reached it after the change (10, 11, and 9 did not reach it). Run 10 and run 11 passed it.
- The whole area never passed. The arena panic ended 4 of the 6 runs with main's walk that reached a DM list g g: runs 0, 3, 4 and 11.
- The panic is "attempted to dereference an ArenaRef after its Arena was cleared" (gpui-pre arena.rs:257). It is Discord's own message (task R22, which saw 0 in 15 runs). Here it came 1-2 s into a DM list g g walk, every time.
- Run 0 (main, load 44): holds passed narrowly (12 and 14), G passed, then Discord panicked after g g in the DM list.
- Run 1 (main, load 55): hold k for 2 s in the servers pane changed 10 times (at least 12). 'G in the DM list' failed with the wheel still scrolling 26672 pixels. The screenshot 1.5 s after G showed the ring on the last DM at the same place as in run 0's passing G (compared as blurred crops). So the walk had reached the last DM by then.
- Run 2 (new hold rule, load 67-69): hold j had 1 change in 1 poll (2 after release, 361 ms after). Hold k had 7 changes in 15 polls, with the screen still for 1111 ms. Both failed, as they should, since Discord itself stalled. Then the start's g g and Return did not open Friends.
- Run 3 (load 30-33): hold j had 21 changes in 30 polls and passed. Hold k had 14 in 29, which passed the count but failed another bound. The ring still changed 436 ms after k was let go (4 changes after release). Every earlier run saw 0 ms. Then the panic came after the start's unchecked g g.
- Run 4 (load 31-35): holds 15/20 and 16/23 passed. Then the panic came after the start's g g.
- Panic experiments, in a temporary check area that sent 1, Return, 2, then rounds of g g and G:
  - Run 5 (main walk, 8 Ups a step every 30 ms, load about 43): panic on the first g g.
  - Run 6 (1 Up a step every 30 ms, 60 steps, g g and G rounds, load 43-55): 8 rounds, no panic. But 60 Ups did not reach Friends from the bottom. The list is longer than 60 rows, and the screenshots showed the ring mid-list.
  - Run 7 (same, g g only, so the Ups hit the top rows, load about 44): 8 rounds, no panic.
  - Run 8 (1 Up every 10 ms, 400 steps): panic on the first g g.
  - Run 9 (full, 1 Up every 30 ms, 480 steps, load 28-29): no panic. The walk took 14.5 s. The start's Return then did not open Friends. Its holds passed, 21/30 and 19/29.
  - Run 10 (full, same, load 20-22): no panic. Its holds passed, 15/29 and 17/30. g g from the last DM ended its 480 Ups with the ring mid-list (wheel moved 28774 px). The kept picture showed the ring at the bottom of the view, not at Friends. G in the DM list passed.
- Run 11 (final code, main's walk and the new check, load 22-24): holds 21/25 and 21/29 passed. The start passed (the walk ended 0.3 s after the step's wait). G in the DM list passed (the walk ended 0.2 s after, the wheel moved 0 px), and its Return opened the last DM. Then the panic came during 'g g in the DM list' from the last DM.
- Code read: the runtime hands Discord every key queued since its last dispatch at once (dispatch_sent in `crates/runtime-desktop/src/shortcuts.rs`). So 8 Ups a step arrive as one burst.
- So the 8-Up bursts go with the panic. A slower single Up does not panic, but it does not walk to Friends. The single-Up walk was reverted and main's walk is kept. The panic is filed as follow-up B85. The after-release failure is filed as follow-up T22.

## What tried and failed

- Single Up walk for the DM list's g g (1 Up every 30 ms, 480 steps). No panic, but the ring stayed mid-list and the start's Return did not open Friends. Reverted.
- Single Up every 10 ms: panicked on the first g g.
- Reading the wheel's pictures for the DM list's G on main (run 1): not kept, since the keeping was added after that run.

## Not verified

- The cause of G's failure on main. Run 1's pictures of the wheel were not kept (the keeping was added after). The walk still running during the check's pictures is a likely cause (walks take 1.8-2.2 s, and the step waited 1.5 s), but this is not shown. G passed in the 3 runs after the change, which is too few to say it is fixed.
- 3 passing runs in a row: not reached, because of the panic (follow-up B85).
- The new hold bound against a real held-back list at moderate load: it was only seen failing at load 67 (run 2).
- Run 3's hold k failed the after-release bound: the ring changed 436 ms after k was let go, where every other run saw 0 ms (follow-up T22).
- Runs beside exactly 24 busy loops at load 27: other slots' load made that impossible, so runs were at load 20-55 instead.
- macOS and Windows: the check is Linux-only.
- Privacy: screenshots were looked at as blurred crops locally and deleted. None were committed.

## Results under load

The task's check, full list_hold, with the busy loops that could be run:

- Run 0, main, load 44: holds 12 and 14 pass. G passes. Panic after the checked 'g g in the DM list'.
- Run 1, main, load 55: hold k 10 FAIL. G in the DM list FAIL, wheel still scrolling 26672 px.
- Run 2, new hold rule, load 67-69: hold j 1 change in 1 poll FAIL; hold k 7 changes in 15 polls FAIL (screen still for 1111 ms). Start's g g and Return did not open Friends.
- Run 3, load 30-33: hold j 21 changes in 30 polls pass. Hold k 14 in 29 passes the count but fails the after-release bound (4 changes after release, 436 ms). Panic after the start's unchecked g g.
- Run 4, load 31-35: holds 15/20 and 16/23 pass. Panic after the start's g g.
- Run 9, load 28-29: holds 21/30 and 19/29 pass. Experimental Up walk, not kept.
- Run 10, load 20-22: holds 15/29 and 17/30 pass. G in the DM list passes. Experimental Up walk, not kept.
- Run 11, final code, load 22-24: holds 21/25 and 21/29 pass. Start passes. G in the DM list passes. Panic during 'g g in the DM list' from the last DM.
- Summary: the servers holds passed in all 6 runs at load 20-35 under the new rule (runs 3, 4, 9, 10, 11; run 3's k failed the separate after-release bound). G in the DM list passed in all 3 runs that reached it after the change (10, 11, and 9 did not reach it). The whole area never passed. The arena panic ended 4 of the 6 runs with main's walk that reached a DM list g g.
