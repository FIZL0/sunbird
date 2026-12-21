# B131: ring-row on Discord 2.0.101321

## Setup

The task calls 2.0.101321 the staged build, but the updater has since staged 2.0.101652 (build ID
e1e97e733f12496139c453c9003739af10b7ee64) in its place. So 2.0.101321 was downloaded from web/discord.json's
`previous` linux-x86_64 entry (sha256 50cbc796…, matches), unpacked with
`brotli -dc | tar -x --strip-components=1 files`. `readelf -n` gives the task's build ID
26e9f236452a9e7954f29fdb326c02c4d29ada31.

Ran on a copy of the data folder. Command:

    VIMCORD_CHECK_AREAS=list_hold DISCORD_APP=<2.0.101321>/bin/discord-phoenix LIBDISCORD_DATA_DIR=<copy of the data folder> SUNBIRD_LOG=<log> sh scripts/dev-linux.sh vimcord-check

## Before (main's code)

The check failed on main in two ways.

1. Unit tests. The two new tests, run against main's ring_slot.rs, failed:
   `test result: FAILED. 28 passed; 2 failed`.
   - the_build_id_picks_the_2_0_101321_layout: left [].
   - the_heap_scan_finds_a_2_0_101321_page: Err((NoChain, NoHeap)).
2. Live, one start. 7 lines "ring row: no layout for this Discord build
   (26e9f236452a9e7954f29fdb326c02c4d29ada31)". None of the 7 walks followed the ring; all ran at the fixed pace:
   "walked Up: 40 steps in 12509 ms", "walked Down: 100 steps in 5811 ms".

The task's wording ("chain A missed (NoChain), and so did the heap scan (NoPage)") is from before B132, which made an
unknown build refuse without reading the heap. The cause is the same: no layout.

vimcord-check itself ended "passed", since the fixed pace reaches the list's ends here. The failing part is the log
and the walks.

## The fix

Layout V2_0_101321 in crates/runtime-desktop/src/ring_slot.rs with T69's numbers:

- page_size 0x4180
- slot 0x40d4
- signature (0x40c0, 0x988b8ddfb4a22f65)
- chain root 0x18cecc20
- entry_next 5248
- page_pointer 6456 (0x1938, the task's correction, not 6464)

GD033504 (2.0.1) takes the same signature word at 0x3dd0 (slot-0x14), seen in B124's one start. A signature only
picks between several pages found and never rejects a lone one.

Tests:

- the build ID picks the layout.
- the heap scan finds the page, and the signature picks between two.
- B132's look-alike test on unknown builds now covers this layout too.

Unit tests after: 30 passed, 0 failed.

## After (live)

Same command, this branch, two starts (load about 2 to 5). Both ended "vimcord-check passed: no panic, every key had
its effect". Neither log has any "ring row" line, so no "and so did the heap scan" and no chain A miss: chain A hit.

All 7 walks of each start read the ring, with 0 reads failed. The first G in the DM list and the g g after it:

- Start 1: "walked Down: 27 steps in 9135 ms; ... 22 of its batches moved the ring", "walked Up: 13 steps in 5459 ms;
  ... 10 of its batches moved the ring".
- Start 2: "walked Down: 25 steps in 4770 ms; ... 22 of its batches moved the ring", "walked Up: 13 steps in 5359 ms;
  ... 10 of its batches moved the ring".

The last G in each start was in a server's channels pane, and it moved the ring too (3 batches in start 1, 2 in start
2). The two walks per start that moved nothing are the g g presses with the ring already on the first row.

## Review

A fresh review of the diff found nothing missing and no code fault. Two small points were fixed: the layout's doc
comment now gives the runtime's miss rate, and the look-alike test covers the new layout.

## Follow-up

R81 measures 2.0.101652, which has no layout, so ringed-row and ring-row give failed there.

## Cleanup

The download, the unpacked build, the data folder copy, the logs and the screenshots (private chats, not opened) were
in the session scratchpad and are deleted. The installed Discord and its data folder were not changed.

## Not verified

- Writing through ring_row on this build: vimcord only reads (T69's control wrote through /proc/<pid>/mem).
- The signature word on 2.0.1 beyond B124's one start.
- The heap scan live on this build with this branch: chain A hit in both starts, so the scan never ran. T69 saw it find
  the page in 2 of 3 starts with the same page size and slot, and a unit test covers it.
- Windows and macOS: the ring slot is Linux only.
