# B116: G in the DM list at load 85 to 95

## Question

B107's runs on 2026-12-15 failed 'G in the DM list' in all 4 runs on main that reached it. At load 85 to 95, G stopped short of the last DM.

Task: make G reach the last DM at this load. The check must pass 3 runs in a row with the load held at 85 to 95.

## Reproduction on main (before)

Command: `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check`, with LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix and SUNBIRD_LOG set to a file in my session scratchpad.

The load came from a scratchpad script of busy loops (`sh -c 'while :; do :; done'` under timeout). It kept the runnable-task count near a target of 90 to 96. It started only after the probe's Friends click (see below), and I stopped it by pid when the check ended. The loads quoted are the check's own 1-minute load lines just before and after G.

The probe was a local edit to scripts/dev-linux/check-list-hold.sh. I never committed it and removed it after. It did three things:

1. At the start of the list_hold steps it opened the DMs (1, g g, Return), wheeled the DM list to its top and clicked Friends. So the unchecked g g before G starts on Friends. Without this, every run panicked Discord in that g g. B115 covers this: g g from the bottom of the list crashes Discord. My first run, main1, at idle, panicked there.
2. It let the servers-pane steps 'G after the held j' and 'g g after the held k' go on. These fail at this load (a known load failure, T30). Without the probe they end the run.
3. It stopped the run right after G's end check, before the g g from the last DM that panics (B115).

A first try of the probe wheeled the list during the load (run main2). The wheel did not scroll and Friends was not clicked, so that run is void.

Runs on main:

- main3 (load 86 to 88): G passed. Walk of 100 steps in 7.1 s.
- main4 (load 87): G passed. 6.8 s.
- main5 (load 94): FAIL 'G in the DM list'. The wheel still scrolled the DM list (28594 pixels moved, more than its 24 pixels of padding), so the ring was not on its end row. The walk took 100 steps in 7.0 s. G fell short of the last DM by about a screen.

Discord's own log ('foreground hang trigger=late_frame active_ms=...') showed frames of 150 to 870 ms at this load.

Cause: G sent 100 fixed steps of 8 Downs each (60 steps at 30 ms, 40 at 100 ms). That is 5.8 s plus the time to send. Downs only move the ring as far as the rows Discord has drawn. At this load Discord moved the ring only a few rows per frame. So 7 s of frames was not enough for the whole DM list.

## What I changed

Files: plugins/vimcord/src/dm_list_walk.rs, plugins/vimcord/src/dm_list_walk_tests.rs, scripts/dev-linux/check-list-hold.sh.

- G now paces its batches on the ring's row, as g g has since B107 (`DOWN_WATCH` in dm_list_walk.rs, given to `Walk::Down`'s pace). RingWalk and press.rs's loop are unchanged. Each batch is G's usual 8 Downs. After a batch, vimcord reads the ring every 50 ms until it moves, then waits 30 ms (`DOWN_SETTLE_MS`, the same as STEP_MS) and sends the next batch.
  - Three batches in a row that move nothing for 1 s each end the walk. That means the ring is on the last DM.
  - The walk still ends at 15 s whatever happens.
  - Where ringed-row cannot read the ring, G keeps its old fixed steps.
- G's wait after a move is short. g g's wait is as long again as the move took, 200 to 1000 ms. G's Downs never made Discord panic (B85), so G does not need that wait. With g g's wait (fix1, fix2) the walk took 12 to 15 s, and in fix2 it ran out of its 15 s.
- A first try sent 40 Downs a batch, as g g sends 40 Ups. It had a separate batch size and a one-line press.rs change. With 40 (fix3) the walk used its whole 15 s. With 8 (fix4) it ended by itself in 12.9 s. So 8 was kept. The batch-size field and the press.rs change were removed.
- check-list-hold.sh: check_dm_list_at_end now waits up to 3 s for the hover look that the wheel's pointer leaves on a row to go away, before it takes its last picture. This adds two shell functions: check_dm_list_hover_gone, and check_dm_list_changed, which counts the masked pixels (it was inline before). At this load Discord had not redrawn that row 300 ms after the pointer left. The check then counted it as the list scrolling: 1244 pixels in fix2 and fix4. The ring was on the last DM and the list was at its end. I looked at the kept pictures (dm-end-wheel-c.png and dm-end-wheel-moved.png): only the hovered row and the scroll bar differ. B107's main4 failed with the same 1244 pixels, so it was likely this check flake and not G falling short. This file is outside the task's listed files. I changed it because the task's own check failed on it.
- Host tests: `cargo test --locked -p vimcord-host-tests dm_list_walk` passes 19 tests. The test Discord's rows per batch is now a field: 15 for g g, 8 for G. New tests:
  - G and g g both pace on the ring.
  - G reaches the last DM with frames of 16, 300, 450 and 580 ms, within 15 s. Each batch after a move goes within one read plus 30 ms.
  - With every frame at 870 ms, G ends at its 15 s limit short of the end. This is the walk's known limit.
  - At idle G ends sooner than its fixed walk, and sooner than g g with its waits.
  - Two dropped batches in a row do not end it.

## Runs with the change (after)

Same command and probe.

- fix1 (first try, 40 Downs, g g's waits; load 95): passed. 11.9 s.
- fix2 (same; load about 95): G reached the end, but the check failed on the hover look (1244 pixels). The walk ran out of its 15 s.
- fix3 (40 Downs, 30 ms wait; load 93): passed. The walk used its 15 s.
- fix4 (8 Downs, 30 ms wait; load about 95): G reached the end, but the check failed on the hover look (1244 pixels). This led to the check fix.

With the final code and the check fix:

- fix5 (load 99 to 100, above the band): passed. 54 steps in 13.1 s, 50 moves. The ring stayed put at the end.
- fix6 (load 90 to 92): passed. 10.6 s, 40 moves.
- fix7 (load 86 to 87): passed. 13.4 s, 40 moves.
- fix8 (load 91 to 93): passed. 10.6 s, 45 moves.
- idle1 (load 14): passed. 4.9 s, 23 moves. The old fixed walk took 5.8 s.

fix6, fix7 and fix8 are the task's check, 3 passing runs in a row at 85 to 95.

## Not verified

1. The whole list_hold area at this load. The probe skipped the servers-pane failures (T30) and stopped before the g g from the last DM, which panics Discord (B115, waiting on a person's choice). So 'Return after G', the second g g and Ctrl-d were not run.
2. B107's main2 failure ('cannot focus the servers list first: failed', ring not moved). I did not see it in my runs, and the fix does not touch the refocus.
3. Frames of 870 ms throughout. The walk ends at 15 s short. This is a host test only, not seen live.
4. A server's channel list with G. Not run, because list_hold stops before it here.
5. macOS and Windows. The walk is Linux only.
6. How G feels to a person. At idle it ends about 3 s after the ring reaches the end, because it waits to see the ring stay put. A key still stops it at once.

## Review

The spec review found three things, all fixed:

- The host tests moved 15 rows a batch while G sends 8.
- The 870 ms frames were not tested.
- The frame figures in the doc and the tests disagreed.

It also noted two things I left as they are. check-list-hold.sh is outside the brief's files (kept, see above). main2's focus failure is not handled (not reproduced, noted).

## Privacy

Screenshots were looked at only locally, in the session scratchpad, a few of the DM list to judge the hover look. They are deleted. Nothing is committed. Discord's logs stay in the scratchpad.
