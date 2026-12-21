# R79: does Discord alone panic on fast Up keys in the DM list?

Result: yes. Discord Phoenix panics with no Sunbird hook and no Sunbird key sender. It is Discord's own bug.

## Runs

Each run is 10 walks. Each walk is 300 Downs 30 ms apart to the last DM, then Ups. Load was 0.5 to 1.6 throughout.

| Run | Ups | Walks panicked | Panic lines |
|---|---|---|---|
| gate-only (`SUNBIRD_GATE_ONLY=1`: no detours, no sent keys, no plugins) | 300 Ups 20 ms apart (about 24 ms real, 7.3 s) | 0 of 10 | 0 |
| full runtime (hooked Discord, plugins `["vimcord"]` built from this tree; vimcord's sender unused by the Ups) | same wtype Ups | 0 of 10 | 0 |
| gate-only | Ups in batches as vimcord's g g sends them, but from wtype: 25 batches of 40, no wait inside, 200 ms between (9.3 s) | 2 of 10 (walks 2 and 6) | 4 lines containing "panicked" per panic, 8 in total; Discord restarted after each |

The panic line:

`thread 'main' panicked at .../vendor/gpui-pre/src/arena.rs:257:14: attempted to dereference an ArenaRef after its Arena was cleared`

It was seen with `RUST_BACKTRACE=1`. The frames are unsymbolized (`<unknown>`). The first gate-only batch log has the line "SUNBIRD_GATE_ONLY: only the access gate is open".

## Meaning

No Sunbird hook and no Sunbird key sender is needed for the panic. Ups in batches, with no wait between them, are enough. B115 should stop walking: take the wheel-based g g, which is the recommended answer on its DECIDE. Nothing in the runtime needs digging.

Paced Ups did not panic at this low load. B85 (run 13) did see paced 20 ms Ups panic at load 37, so pacing is no fix.

Beyond the task's plan: the batch run. The plan's paced run was negative, and it left open whether delivery alone does it.

## How it was run

Scripts are in this folder: `hold.sh` (takes vimcord-check's lock, starts headless sway, waits for the quit file), `start.sh`, `stop.sh`, `walk.sh`, `key.sh`.

To reach the DM list in gate-only Discord: F6 four times from a fresh start, then Shift+Tab, then Tab. Discord's jump lands on the list itself, and there is no ring until then. Only F6, Shift+Tab, Tab and arrows were sent, never Return.

The worktree's vimcord plugin was packed into the Discord data folder for the full run, as every vimcord-check does.

## What was tried and failed

- The task's `wtype -d 20` paces only typed text, not `-k` presses, so `walk.sh` uses `-s 20` after each key.
- Arrows right after F6 moved nothing, as there was no ringed row yet.
- The first walk attempt failed to load because the exploration Discord was still running. `stop.sh` only closes its own log's Discord. A panicked Discord's crash screen also stayed until the next stop. So `walk.sh` now stops the previous log's Discords before each restart. That edit was made after the runs, and only `sh -n` checked it.
## Not verified

- A physical keyboard's held Up. There was no physical keyboard; only wtype, at load about 1.
- Paced Ups under high load in gate-only Discord. Not run: the batch run already answers the question.
- Whether vimcord's own g g still panics today. Not run.
- Why Discord panics. The frames are unsymbolized.
- `walk.sh`'s crash-screen fix after its edit.
- Screenshots were looked at only for the gate-only paced run's walks (they showed the ring at the last DM after Down, and on Friends after Up) and for the start-up exploration. Not for the full or batch runs.

Screenshots and logs held private chats. They were deleted, and none is committed.
