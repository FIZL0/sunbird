# T90: the heap scan's log line in a live start where chain A misses

## Question

T84 added the log line "ring row: chain A missed (...); the heap scan found the page at 0x... in N ms" in
live_slot (crates/runtime-desktop/src/ring_slot.rs). T84 never saw it live, because its one live start hit
chain A. This task runs the check until a live start logs the line. No code changed.

## Result

The line was seen in start 5 of 5. Verbatim:

`ring row: chain A missed (NoPage); the heap scan found the page at 0x5652a7bb39c0 in 16.6 ms`

The load average was about 96 then (78 to 96 over the hour). 16.6 ms fits T84's probe times on Discord's own
heap (17 to 21 ms).

Chain A missed in 1 of 5 starts. B108 saw it in 7 of 16.

## What I did

- Ran the check one start at a time:
  `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check release`
- Used tools/starts.sh in this journal folder. It runs starts in turn and stops at the first start whose log
  has the heap scan line.
- The only caller of the ring read (ringed_row) is the DM list's paced g g / G walk in vimcord
  (plugins/vimcord/src/press.rs, `walked`). So the list_hold area's "g g in the DM list" step is what reads
  the slot. The read happens right after "[vimcord] walking Up: 40 steps" is logged.

## Starts

- Starts 1 to 4: chain A hit. A hit logs nothing, so no line appeared. In start 1 the walks read the ring
  with 0 failed reads. In starts 2 to 4 the walk started ("walking Up: 40 steps") and Discord panicked before
  the walk ended. The read comes first in the walk, and no ring row miss line was logged, so chain A hit.
- Start 5: chain A missed, the heap scan found the page in 16.6 ms, and the line above was logged.
- Every start, 1 to 5, ended in the known panic at "g g in the DM list: the ring goes to Friends"
  ("attempted to dereference an ArenaRef after its Arena was cleared", gpui-pre arena.rs:257). This is B115's
  panic (journal/2026-12-15-B115-gg-dm-list-panic). It is also present on main with chain A hits, so the scan
  did not cause it. vimcord-check failed in every start for that reason only.

## Cleanup

- Deleted the 5 screenshot folders.
- The check kept its own panic logs and maps under ~/.local/state/sunbird/vimcord-check-panics/. That is the
  check's design, so I left it as is.
- Discord is not running.

## Not verified

- The [heap] size in start 5. The kept maps file has no [heap] line, probably because it is the crash
  screen's maps. So ms per MB for this start is unknown.
- Later calls on the kept page. Only one read logged the line before the panic, so the kept page that carries
  later calls was not seen in this start. B108 saw it.
- Windows and macOS. The code is Linux only.
- Idle machine times. The load was 78 to 96 throughout, so idle times are likely lower.
