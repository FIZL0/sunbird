# T97: the [heap] size in a live start where chain A misses

## Question

T90 saw the heap scan's log line live, but its maps had no [heap] line, so the scan's cost per MB was
unknown. This task runs the check until a live start logs the line again, now with the [heap] size in it.

The code change: live_slot in crates/runtime-desktop/src/ring_slot.rs reads the [heap] range once. Both scan
log lines now name its size, as whole MB (len >> 20), to avoid a float cast lint:

- "ring row: chain A missed (...); the heap scan found the page at 0x... over N MB in T ms"
- the both-missed line: "... over N MB in T ms"

## Result

The line was seen in start 13 of 13. Verbatim:

`ring row: chain A missed (NoPage); the heap scan found the page at 0x55b7d1c30300 over 45 MB in 9.9 ms`

The load average was about 3.6. That is about 0.22 ms per MB. T90's miss took 16.6 ms at load about 96, with
its size unknown. T84's probe on Discord's heap took 17 to 21 ms under load. B108 saw heaps of 41 to 53 MB, so
45 MB is within that range.

In start 13 the later five walks read the kept page with 0 failed reads, and vimcord-check passed with no
panic. So the kept page that carries later calls was seen live. T90 listed that as not verified.

Chain A missed in 1 of 9 starts that reached the walk. T90 had 1 of 5. B108 had 7 of 16.

## What I did

- Ran the check one start at a time:
  `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check release`
- Used tools/starts.sh in this journal folder. It runs starts in turn, keeps each start's log and the runtime
  lines, and stops at the first start whose log has the heap scan line.

## Starts

- Starts 1 and 5: the release build of phoenix-loader was SIGKILLed (low memory, other slots were building).
  No Discord start.
- Starts 4 and 6: failed at "hold j/k for 2 s in the servers pane: the ring keeps up" (the ring changed 0
  times). No DM-list walk.
- Start 3: the known B115 panic at "g g in the DM list: the ring goes to Friends". Chain A hit before it.
  See journal/2026-12-15-B115-gg-dm-list-panic.
- Start 12: load 96. The hold-j timing failed. This is unrelated to the ring read.
- Starts 2 and 7 to 11: passed. Chain A hit.
- Start 13: chain A missed, the heap scan found the page over 45 MB in 9.9 ms, and the check passed.

## Cleanup

- Deleted the scratch run folders (logs and screenshots).
- Discord is not running.
- The check kept its own panic logs under ~/.local/state/sunbird/vimcord-check-panics/. That is the check's
  design, so I left them as is.

## Not verified

- A both-missed start's line. It never happened, so the "over N MB" form of that line is not seen live.
- Windows and macOS. The code is Linux only.
- Ms per MB is one number from one miss sample.
