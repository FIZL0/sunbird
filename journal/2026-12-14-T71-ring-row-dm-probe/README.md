# T71: R30's skipped checks run live, signed in: the ring-row call's write path and the refocus order

## What I did

- Signed in by running with `LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix` (as T41 found).
- Ran under R30's launcher (`../2026-12-10-R30-ring-row-miss/tools/launcher.py`, with `R30_AREA=t71`). The launcher reads chain A's slot from /proc after each step. The ring position comes from `tools/ring.py` (pixel 0,176,244, 1280x800).
- Ran a temporary probe that was never merged. It is saved as `tools/probe.patch`. The area script is `tools/check-t71.sh`.
- The probe logged these things:
  - In ring_row: the slot before the write, the thread it ran on, and the slot read back 13 times over 3 s.
  - In shortcuts.rs: when each sent key was queued, and when GPUI's dispatch drained it. Both with microsecond wall-clock times.
- vimcord ran one of three orders after each G walk ended:
  - A: refocus (focus_pane_list: servers list, DM list, Shift+Tab, Tab queued), then ring_row at once. This is F47b's order.
  - B: refocus, wait 1 s, then ring_row.
  - C: ring_row alone.
  Run 1 did A with id 106. Run 2 did B and C with id 1.
- The lines are kept in `probe-output.txt`: first the check's lines of run 2, then those of run 1, then the runtime log lines of run 2, then those of run 1 (the R30 [start] lines and the "T71 probe" numbers tell them apart).
- Cleanup:
  - The probe was reverted. `git status` is clean apart from this journal.
  - The clean dev pack of vimcord was put back in `~/.local/share/discord-phoenix/sunbird/plugins`.
  - Screenshots and logs were deleted unopened.
  - One start of run 2 was refused, because another task's check had its Discord up in its own headless sway. I waited for that pid to exit and did not close it.

## Result

### Write path (R30's check 1)

- ring_row returned Ok in all 3 calls.
- Chain A found one page on every read, header 0x4071.
- The slot read back the written id at once.
- The Linux write path works through the real call. It now also works in R30's exact setup: DM list, after G, slot read before and after.

### Threads and timing

- vimcord's calls (ring_row, send_key) run on the runtime's "sunbird-wasm-exec" thread, not on GPUI's thread.
- The queued keys are drained on GPUI's thread (unnamed). The four refocus Tab pairs drained 1.7 to 3.2 ms after they were queued. Other keys in run 1 (the walks' Downs, 1, 2) drained between about 0.1 ms and 20 ms after queueing.
- So this is a real race. The write does not always come first.

### Order A (F47b)

- The Tabs were queued at time t. The write came 28 µs later, on the wasm thread.
- The slot read 106 at +0.05, +1 and +2 ms.
- GPUI drained Shift+Tab and Tab at +2.8 ms after the write.
- The slot read 9 at +5 ms and stayed 9 for 3 s.
- So the write landed first, and the Tabs overwrote it: the slot changed between the +2 ms and +5 ms reads. R30's guess for F47b run 3 is confirmed live.
- After this the list was left stuck:
  - The ring sat on a narrow box outside the list (x 360-371).
  - Later g g and Down did not move the slot.
  - The next G walk never logged its end. Run 1 stopped there, with that FAIL.

### Order B

- The Tabs drained 3 ms after they were queued. The write came 1 s later.
- The slot held the written id (1) for all 3 s of reads. No overwrite.
- So a write made after the Tabs are handled is kept.

### Order C

- No Tabs. The slot held 1 for 3 s. This is the control: a write with no Tabs is kept, too.

### Row ids

- Row ids are not stable across starts any more.
  - Run 1: Friends 0x1, the row below 0x60, last DM after G 0x2f.
  - Run 2: Friends 0x80, the row below 0xb2, last DM after G 0x8c.
- R30's runs had Friends at 0x69 (105), and the rows below it were consecutive.
- So 105, 106 and 108 are not row ids on this build and account. This is the likely cause of B97. T41 wrote 106 and 108, and the ring vanished.
- With an id that is no row (1 in run 2, 106 in run 1), the ring did not move to any row.
- In run 2, after orders B and C, a pointer move over the list then set the slot to 0xa, and the ring vanished from the list, like B97. In run 1, after order A, the slot stayed 9 (the Tabs' value) through the pointer move.

### Launcher exit

- Run 2's vimcord-check printed "passed: no panic". The launcher still logged exit 1. I did not look into why. Run 1's exit 1 was the walk FAIL.

## For a caller (next)

- If vimcord calls ring-row again, write only after the refocus Tabs are drained. Order B works. Or skip the Tabs when a write follows. A wait of a few ms would likely do (the Tabs drained within 3.2 ms here), but that is a race: wait for the drain, not a fixed time.
- `tools/probe.patch` and `tools/check-t71.sh` are as run 2 left them (orders B then C, id 1). Run 1 (order A) used the same code with `let id = 106;`, without the `let n = n + 1;` line, and with an A round before the B and C rounds in `check_t71_steps`.
- Learn the row id by reading the slot in the same start. Never use a hard-coded id.

## Not verified

- Whether the ring is drawn on the written row when the id is a real, drawn row. Both runs wrote ids that were no row. I chose those ids before I learned that ids change between starts.
- The drain delay under heavy load. There were only two runs.
- Why run 2's launcher exit was 1 when the check passed.

## First attempt (logged out)

- Discord Phoenix was logged out, so the live probe could not run. The check exited 1 on Discord's login screen, and every step failed.
- The screenshots were deleted unopened, and `/tmp/sunbird-vimcord-check.log` was deleted.
- T49's findings still stand (`../2026-12-14-T49-ring-row-write-order/README.md`).
