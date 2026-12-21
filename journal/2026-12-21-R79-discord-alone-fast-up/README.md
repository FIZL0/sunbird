# R79: does Discord alone panic on fast Up keys in the DM list?

Result: yes. Discord Phoenix panics with no Sunbird hook and no Sunbird key sender. It is Discord's own bug.

## Runs

Each run is 10 walks. Each walk is 300 Downs 30 ms apart to the last DM, then Ups. Load was 0.5 to 4.4. Every run used `LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix`, `RUST_BACKTRACE=1` and a log file of its own per Discord start (`start.sh`).

Two kinds of Ups, both from wtype:
- paced: 300 Ups 20 ms apart (about 24 ms real, 7.3 s).
- batch: g g's batch size and wait, 25 batches of 40 with no wait inside and 200 ms between (9.3 s). Whether wtype delivers a batch exactly as vimcord's sender does was not checked.

| Run | Ups | Walks panicked | Panic lines | Walks checked by picture |
|---|---|---|---|---|
| gate-only (`SUNBIRD_GATE_ONLY=1`: no detours, no sent keys, no plugins) | paced | 0 of 10 | 0 | walks 1, 2, 5, 10: moved from the last DM to Friends |
| full runtime (hooked Discord, plugins `["vimcord"]`) | paced | 0 of 10 | 0 | none |
| full runtime, rerun | paced | 0 of 10 | 0 | all ten: last DM to Friends |
| gate-only, first batch run | batch | 2 (walks 2 and 6) | 4 lines with "panicked" per panic, 8 in total | none; how many of the other 8 walks moved is unknown |
| gate-only, second batch run | batch | not usable | 0 | walk 1's Ups lost the ring mid-list; walks 2 to 10 moved nothing |
| gate-only, third batch run (fresh Discord before each walk) | batch | 0 of 10 | 0 | all ten started on the last DM; some reached Friends, others (3, 7, 10) lost the ring mid-list |

The answer rests on the two panics of the first batch run. A panic needs no picture to count; the low rate (2, then 0 of 10) means it is not reliable to reproduce this way.

The panic line:

`thread 'main' panicked at .../vendor/gpui-pre/src/arena.rs:257:14: attempted to dereference an ArenaRef after its Arena was cleared`

It was seen with `RUST_BACKTRACE=1`. The frames are unsymbolized (`<unknown>`). The first gate-only batch log has the line "SUNBIRD_GATE_ONLY: only the access gate is open".

## Meaning

No Sunbird hook and no Sunbird key sender is needed for the panic. Ups in batches, with no wait between them, are enough. B115 should stop walking: take the wheel-based g g, which is the recommended answer on its DECIDE. Nothing in the runtime needs digging.

Paced Ups did not panic at this low load. B85 (run 13) saw paced 20 ms Ups panic at load 37 with Sunbird in the process, so pacing is unlikely to be a fix (not shown for Discord alone).

Seen in the batch runs: batched Ups can also leave the ring nowhere mid-list, and later keys then move nothing. That is the same thing that made the second batch run unusable.

Beyond the task's plan: the batch run. The plan's paced run was negative, and it left open whether delivery alone does it.

## How it was run

Scripts are in this folder: `hold.sh` (takes vimcord-check's lock, starts headless sway, waits for the quit file), `start.sh`, `stop.sh`, `walk.sh`, `key.sh`.

To reach the DM list in gate-only Discord: F6 four times from a fresh start, then Shift+Tab, then Tab. Discord's jump lands on the list itself, and there is no ring until then. Only F6, Shift+Tab, Tab and arrows were sent, never Return.

The worktree's vimcord plugin was packed into the Discord data folder for the full run, as every vimcord-check does.

## What was tried and failed

- The task's `wtype -d 20` paces only typed text, not `-k` presses, so `walk.sh` uses `-s 20` after each key.
- Arrows right after F6 moved nothing, as there was no ringed row yet.
- The first walk attempt failed to load because the exploration Discord was still running. `stop.sh` only closes its own log's Discord. A panicked Discord's crash screen also stayed until the next stop. So `walk.sh` now stops the previous log's Discords before each restart. That change, and the fresh Discord per batch walk, were made after the first batch run; the full-runtime rerun and the second and third batch runs used them.
## Not verified

- A physical keyboard's held Up. There was no physical keyboard; only wtype, at load about 1.
- Paced Ups under high load in gate-only Discord. Not run: the batch run already answers the question.
- Whether vimcord's own g g still panics today. Not run.
- Why Discord panics. The frames are unsymbolized.
- Which walks of the first batch run moved, beyond the two that panicked.
- The stop before a restart after a panic: added after the only run that panicked (restarts between batch walks did work).

Screenshots and logs held private chats. They were deleted, and none is committed.
