# B124: ring-row on Discord 2.0.1

## Before (main's code)

Command: `VIMCORD_CHECK_AREAS=list_hold DISCORD_APP=<2.0.1>/bin/discord-phoenix LIBDISCORD_DATA_DIR=<copy of the data folder> SUNBIRD_LOG=<log> sh scripts/dev-linux.sh vimcord-check`,
2.0.1 downloaded from the URL in `web/discord.json` (sha256 1c12ce8e…, matches), unpacked as T100 did.

The check failed on main the way the task says. Its log has three lines:

    ring row: chain A missed (NoArray), and so did the heap scan (NoPage) over 35 MB in 9.3 ms
    ring row: chain A missed (NoArray), and so did the heap scan (NoPage) over 36 MB in 9.0 ms
    ring row: chain A missed (NoArray), and so did the heap scan (NoPage) over 38 MB in 9.8 ms

and the walks fell back to their fixed pace ("walked Up: 40 steps", "walked Down: 100 steps"). The run then ended in
Discord's B115 panic ("ArenaRef after its Arena was cleared") at "g g in the DM list: the ring goes to Friends", as in
T100's runs 4 and 6.

Build IDs (GNU, `readelf -n`): installed build (g66c2368) d63169eff12bb3b2d558d431230859ba1d5391a4; 2.0.1 (gd033504)
d4213d3f6d595e3b8798256a4025d5789dfa1351.

## Finding 2.0.1's page

Probe start on 2.0.1 (one start, signed in, headless 1280x800): R30's `launcher.py` with a temporary area
(`tools/check-b124.sh`, sourced through a temporary line in `vimcord-check.sh`, since removed). It opens the DM list,
snapshots the heap and anonymous memory with the ring on three rows, and then holds Discord so more keys, snapshots
and writes can be sent from outside (`wtype` on the check's sway, `ctl.py peek/poke/snap`).

- The first try failed: with the DM list's ring on its last row, Down does nothing, so the three snapshots p0, p1, p2
  held the same ring row (the ring pixel, R30's `ring.py`, stayed at y 660). Only Up moved it.
- During the hold: Up, Up, Down, Down, a snapshot after each, ring pixel at y 616, 572, 616, 660.
  `tools/stable2.py` (words equal in every snapshot of one ring row, different between rows, small) gave 8 places
  holding kind 1 and the ring's id (0xc8, 0xca, 0xcc), plus counters.
- `tools/where.py` placed each in its malloc chunk. One sits at user+0x3de4 of a 0x3e70 chunk (header 0x3e71), 0x7c
  before its end: the same shape as R28's page (user+0x3fdc of a 0x4070 chunk, 0x84 before its end).
- Positive control: with the ring on id 0xcc (the last row), I wrote 0xc8 to that slot and pressed Down. The ring
  went up to 0xca's row (y 660 to 616), not down. Both that slot and a second copy at user+0xd64 then read 0xca.
  So that word is the slot Down steps from.
- `tools/scan_snap.py` replays the runtime's heap scan with page size 0x3e70 and slot 0x3de4 on all 9 snapshots of
  [heap]: 2 chunks of that size each time, and exactly 1 with a row key at the slot, the page above.
- Chain A: R28's `graph.py` on the last snapshot found 118 paths from the binary's data to the page. The shortest:
  the static at base+0x1bdc1c68 points to a chunk whose +0x2940 holds the page's start. Another path ends with
  +0x1928 (6440, R28's page-pointer offset) holding page+0x10, but its middle step points into a chunk's middle, not
  its start, so it is not chain A's shape. One start cannot show which path lasts across starts (R28 needed two
  to pick chain A, and B108 saw it miss in 7 of 16 starts), so 2.0.1's layout has no chain and uses the scan.

## The fix

`ring_slot.rs` now keeps a `Layout` per build (chain A's offsets or none, page size, slot offset, signature word or
none), picked by the binary's GNU build ID (`Image::build_id`). The installed build (g66c2368) keeps R28's chain A,
page and B108's signature. 2.0.1 (gd033504) has page size 0x3e70, slot 0x3de4, no chain, no signature (its one start
showed no second page to tell apart; the word at slot-0x14 was 0x988b8ddfb4a22f65 in every snapshot of that start,
not checked in another start). On a build with no layout, chain A is not walked (its static means nothing there) and
the heap is scanned with each known layout in turn. The kept page remembers which layout found it.

Tests: 25 ring_slot tests pass (3 new: the build ID picks the layout; the scan finds a 2.0.1 page only under its own
layout; a build with no chain goes straight to the scan, and an unknown build tries each layout).

## After (this branch's code)

Same command as Before, `VIMCORD_CHECK_AREAS=list_hold`, one run at a time. Facts:
- 2.0.1, run 1 (load average about 175 from other agents): the log has no "and so did the heap scan" line. It has:
  `ring row: chain A missed (NoChain); the heap scan found the page at 0x5640acc85640 over 44 MB in 8.0 ms`.
  The g g walk was paced on the ring: `walked Up: 12 steps in 7824 ms; the ring stayed on one row; 9 of its batches
  moved the ring, the slowest in 802 ms (0 reads failed)`. Discord's main thread stalled for 6 s during the walk (its
  watchdog logged `main thread stall ended len_ms=5994 hang=true`), so the walk saw a still ring and stopped short:
  the check failed at "g g and Return in the DM list did not open Friends". Earlier steps in the servers pane (held
  j/k, G, g g) also failed on timing in this run; they passed in the Before run and do not call the ring slot. Read as
  load, not the layout.
- 2.0.1, run 2 (load about 40-60): again no "and so did the heap scan" line;
  `ring row: chain A missed (NoChain); the heap scan found the page at 0x560e1b4fc2e0 over 31 MB in 7.6 ms`. Then
  Discord hit the B115 panic ("attempted to dereference an ArenaRef after its Arena was cleared", gpui-pre
  arena.rs:257) during that first g g in the DM list, before any "walked" line. The check kept the panic's log and
  maps in ~/.local/state/sunbird/vimcord-check-panics/20261215-225119-*.
- Installed build (g66c2368, `~/.local/opt/discord-phoenix`, on its own copy of the data folder, load about 10-55):
  "vimcord-check passed: no panic, every key had its effect". No "ring row" miss line at all, so chain A hit on every
  read. Six ring-paced walks, e.g. `walked Down: 24 steps in 4693 ms; ... 21 of its batches moved the ring`.

So the task's check holds: neither build logs "chain A missed ... and so did the heap scan". The page found in run 2
is a second 2.0.1 start where the scan with 0x3e70/0x3de4 found the page, besides the probe start.

## Cleanup

The download, unpacked 2.0.1 build and both data-folder copies are in the session scratchpad and are deleted at the
end. Heap snapshots (about 80 MB each, 10 of them) were deleted after the analysis; they hold Discord's memory.
Screenshot folders of the four vimcord-check runs were deleted without being opened (they show private chats); in the
probe run only R30's ring.py read the ring's pixel position from them. The temporary source line in
scripts/dev-linux/vimcord-check.sh was removed. The probe tools are in tools/ (check-b124.sh, stable2.py, where.py,
scan_snap.py); they use R30's launcher.py and ctl.py.

## Not verified

- A complete ring-paced g g and G on 2.0.1: run 1 was cut short by a 6 s stall under load, run 2 by the B115 panic.
  The page was found in both; whether the walk then reaches Friends on 2.0.1 waits on B115.
- 2.0.1's chain A: one start cannot show which of graph.py's paths lasts across starts, so 2.0.1 has no chain and
  always scans (about 8 ms, then the kept page). Candidate from the probe start, untested elsewhere: the static at
  base+0x1bdc1c68 points to a chunk whose +0x2940 holds the page's start.
- 2.0.1's signature word: none set. The word at slot-0x14 (page+0x3dd0) read 0x988b8ddfb4a22f65 in every snapshot of
  the probe start; not checked in another start, and only one key-holding 0x3e70 chunk was ever seen, so no tie-break
  was needed.
- The server channel lists on 2.0.1: only the DM list's slot was probed and written. R27 found one slot for both on
  the installed build.
- The write path (ring_row) on 2.0.1 through the runtime: the probe wrote the slot through /proc/<pid>/mem, not
  through ring_row.
- Builds other than these two, and Windows and macOS (the ring slot is Linux only).
