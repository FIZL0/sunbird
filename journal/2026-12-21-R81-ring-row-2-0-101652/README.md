# R81: ring-row on Discord 2.0.101652

## Setup

The staged Discord build is 2.0.101652, GNU build ID e1e97e733f12496139c453c9003739af10b7ee64. Run headless on a
copy of the data folder.

Probe: tools/check-r81.sh (in this folder) holds the start of T69's check-t69.sh and skips the channel opening.
It is sourced by a temporary line in scripts/dev-linux/vimcord-check.sh and run with R30_AREA=t69 under R30's
launcher.py. Helpers: T69's drive.sh, save_start.py, starts.sh, paths.py; B124's stable2.py, where.py, scan_snap.py.

## Before (main's code)

With VIMCORD_CHECK_AREAS=list_hold, vimcord-check stopped at its channel opening: "'open a channel (Ctrl+K Return)':
the quick switcher is not open (saw 'nothing')", though the screenshot showed it open. So no walk ran, and no
"no layout for this Discord build" line was seen live. Main refuses an unknown build in layouts_for (code).

## Measurements

- Page: malloc chunk size 0x4180, slot at user+0x40d4 (as 2.0.101321), kind word just before the id. The word at
  page+0x40c0 (slot-0x14) is 0x988b8ddfb4a22f65 in all 4 starts.
- DM list, first start: Nitro 0x73, Shop 0x74, Quests 0x75, all kind 1.
- scan_snap.py on 5 snapshots of start 1 (ring on 3 rows): exactly one chunk of 0x4180 with a key, each time.
  The other 3 starts each had exactly one such page.
- Write control (through /proc/<pid>/mem): ring on Nitro (0x73), wrote 0x75 to the slot. The ring did not move on
  the write alone (~1 s). Up then put the ring on Shop (0x74), and the slot read 0x74. A plain Up from Nitro would
  have gone to Message Requests, so Discord steps from the written row.
- Runtime check (temporary Layout in ring_slot.rs: page_size 0x4180, slot 0x40d4, signature (0x40c0,
  SIGNATURE_2_0), chain None; reverted). 3 starts of list_hold with the channel opening skipped, all three
  "vimcord-check passed". The heap scan found the page: 37 MB in 9.2 ms, 37 MB in 11.5 ms, 48 MB in 12.8 ms.
  Each start: first G in the DM list "walked Down: 25 steps in ~4770 ms; 22 of its batches moved the ring", then
  g g "walked Up: 13 steps in 5508 ms; 10 batches moved". 0 reads failed on all 7 walks of each start.
- The walks in a server's channels pane moved the ring (1 to 3 batches), 0 reads failed.
- Chain A: paths.py over 4 starts (1444, 1158, 462, 4717 paths) leaves only the static 0x1a0a2e78 -> array -> entry
  (any, or +0x118) -> +0x108 -> +0x10 -> the page's start (its user data, as in ring_slot.rs). Chain A ends on a
  pointer 0x10 past that, so the Chain struct cannot express
  it. tools/chain_a.py, without paths.py's source limit (entry_next 0x1400..0x1500, page_pointer 0..0x3000, pointer
  to page+0x10): 1, 2, 5, 0 chains per start, none shared. So this layout has no chain.
- Also seen on this build: the loader log says page_jump, list_scroll ("virtual list page scroll matched 2 times")
  and media_viewer ("media viewer show matched 2 times") fail. On the data folder copy, "safe mode: plugins stay off
  this start (3 bad sessions in a row)" appeared; the check then turned vimcord on.

## Follow-up

Filed with agent-runner plan:

- B174: add Layout V2_0_101652 to ring_slot.rs, with unit tests as B131 (kind B).
- B175: vimcord-check does not see the quick switcher on 2.0.101652 (kind B).
- B176: the media viewer locator matches twice on 2.0.101652 (kind B). Filed with --force: B145 is in the same
  file but is about the request size, a separate problem.
- B154: note only. The same "matched 2 times" for page scroll on 2.0.101652.

## Cleanup

The scratch build, the data folder copy, the snapshots, the screenshots and the logs were deleted. The temporary
lines in ring_slot.rs and vimcord-check.sh were reverted. The installed and staged Discord and the real data
folder were not changed.

## Not verified

- Server channel lists: the snapshots and the write control were made on the DM list only. In a server's channels
  pane there is only the runtime starts' walks (see Measurements), with no write control.
- Writes through ring_row itself: the control wrote through /proc/<pid>/mem.
- The candidate path 0x1a0a2e78 in fresh starts, or through the runtime.
- Why vimcord-check does not see the quick switcher (B175).
- Windows and macOS: the ring slot is Linux only.
