# T79: run the checks T46 skipped: ring without a list update, other servers, Windows and macOS

## Question

T46 met the ring on a server's channel list, but it did not check three things:

1. The ring drawing with no list update after the write.
2. The same on other servers.
3. Windows and macOS.

## Result

Done for (1) and (2). (3) still has no code to run.

- (1) No list update after the write: the ring does NOT reliably draw on the write alone.
  - 5 first writes on server 1 (one per start, pointer off the list, no key pressed).
    - The ring stayed on the old row through +10 s in 3 starts.
    - It moved to the written row by itself in 2 starts: once by +1.3 s, once between +1.3 s and +5 s.
  - The second write, after `j`: only 2 of 5 starts had the ring still on the channel list after `j`.
    - One stayed through +10 s, one drew between +1.3 s and +5 s.
    - In the other 3, ring.py found the ring outside the channel list column (x from 374-390 to 699; the list is
      x 84-352), so the wait reads of that test did not see the list there.
  - Without a pointer move, a single Down after a write always moved the ring to the row below the written row:
    10 of 10 writes. That counts the 3 after-`j` writes made while the ring was off the list: their Down brought
    the ring back to the channel list, on the row below the written one.
  - So the written row is the cursor even when it is not drawn yet, and the next key draws it.
- (2) Other servers: done.
  - On servers 2-6 of each start (T46's pointer test): 24 tests. One of 25 had no ring found on screen
    (B108 start after-2, server 2), so it is left out.
  - After the pointer moved over the list, the ring sat on the written row in 24 of 24.
  - Before the pointer moved, these tests read the ring at +0.3 s and +1.3 s with no list update. In 8 of 24 it
    had already drawn by itself; in 16 of 24 it was still on the old row at +1.3 s. The longer waits (+5 s,
    +10 s) ran on server 1 only.
  - Down then stepped from the written row in 23 of 24.
  - In the other one (my start, server 2), Down left the ring and the slot where they were (slot 0x87), likely the
    last row of that list. Not looked into.
- (3) Windows and macOS: still not checkable.
  - ring_slot.rs and the ui.ring-row calls are Linux only.
  - The port is F50 (parked, "later").
  - Nothing was run there.

## How it ran

- 5 starts in all, all on this computer, with Discord Phoenix signed in (data folder ~/.local/share/discord-phoenix,
  the Oct 15 build).
- Each start ran T79's steps (tools/check-t79.sh) under R30's launcher:
  `R30_AREA=t79 python3 journal/2026-12-10-R30-ring-row-miss/tools/launcher.py <scratch dir> <repo>`,
  with B97's probe pasted in (temporary, reverted).
- 4 starts were B108's own "after" runs (B108 journal, tools/after.sh, `R30_AREA="t79 b108"`) on B108's final code.
  - B108 ran T79's steps but did not read their ring results (its Not verified says so).
  - I read their check.log files, still in B108's scratch folder, for this task.
- 1 start was mine, on this branch, which has B108's fix from main.
  - Chain A found the page at every read (pages=1, header 0x4071).
  - "T79 server N: HIT" for 6 of 6 servers.
  - No honeypot channel was met.
  - vimcord-check printed "passed: no panic, every key had its effect".
  - The launcher exited 0. (It exited 1 in the first attempt, T46, T71 and B97.)
- In B108's after-1 and after-2, chain A missed in the launcher's replay (slot=none in the R30 lines), and the heap
  scan found the page, so keys were read. In after-3, after-4 and mine, chain A hit.
- Change to tools/check-t79.sh in this attempt (B110): a honeypot guard.
  - A server whose open channel is a honeypot (a channel where any message sent gets the account banned) is
    skipped: "T79 server N: SKIPPED (honeypot channel open)".
  - If `j` opens one, the test after `j` is skipped after an Escape.
  - It uses check_honeypot_moved from scripts/dev-linux/check-honeypot.sh.
  - Neither case happened in my start.

## Numbers

Server 1, ring y ranges in px, at 1280x800:

- after-1: open 245-280, below 292-323, 2 above 189-220.
  - Write 1 stayed 189-220 at +0.3, +1.3, +5 and +10 s. Down 319-354.
  - The 47 px step from open to below, where rows are about 34 px apart, is likely a category heading between
    them (screenshots not looked at). Down still moved one row.
  - After `j` the ring was off the list (702-767, x 378-699; 2 Up then 315-348, x 374-699).
  - Write 2 after `j`: stayed at 315-348 through +10 s. Down 319-354, the row below the written one.
- after-2: open 215-250, below 249-284, 2 above 188-219.
  - Write 1 stayed at +0.3 and +1.3 s, and was on 249-284 at +5 s. Down 283-318.
  - After `j` the ring stayed on 249-284.
  - Write 2 from 188-219 stayed there through +10 s. Down 283-318.
- after-3: open 339-374, below 373-408, 2 above 312-343.
  - Write 1 on 373-408 at +1.3 s. Down 407-442.
  - Write 2 after `j`: stayed at +1.3 s, on 373-408 at +5 s. Down 407-442.
- after-4: open 279-314, below 313-348, 2 above 189-220.
  - Write 1 stayed through +10 s. Down 347-382.
  - After `j` the ring was off the list (702-767, x 378-699; 2 Up then 553-561, x 390-699, an 8 px shape that is
    no list row).
  - Write 2 after `j`: stayed at 553-561 through +10 s. Down 347-382, the row below the written one.
- mine: open 279-314 (slot 0xa2), below 313-348 (slot 0x38), 2 above 189-220 (slot 0xbe).
  - The slot read 0x38 at once after the write, but the ring stayed at 189-220 through +10 s.
  - Down: slot 0x82, ring 347-382.
  - After `j` the ring was off the list (702-767, x 378-699; 2 Up then 613-621, x 390-699, an 8 px shape that is
    no list row).
  - Write 2 after `j`: stayed at 613-621 through +10 s. Down: slot 0x82, ring 347-382, the row below the written
    one.
- Other servers that drew by themselves within 1.3 s:
  - B108 after-1, servers 5 and 6.
  - B108 after-2, servers 3 and 5.
  - B108 after-3, server 5 (at +1.3 s).
  - B108 after-4, server 3.
  - Mine, servers 2 and 6.

## Cleanup

- Probe lines in ring_slot.rs and lib.rs reverted.
- The source line in scripts/dev-linux/vimcord-check.sh reverted.
- /tmp/sunbird-vimcord-check.log deleted.
- Screenshots not looked at (they show private chats and channel names). My start's were deleted. B108's four
  starts' are in that session's scratch folder, which this task does not own; B108's journal says they will be
  deleted.
- Git status is clean apart from the journal.
- The installed vimcord.wasm is a dev pack of this branch. Its plugin code is the same as main.

## Not verified

- (3) Windows and macOS. The code is Linux only, and the port is F50. A Windows VM exists here, but Discord Phoenix
  is not signed in there, and there is no code.
- What makes the ring sometimes draw alone (timing of Discord's own list updates?). Not looked into.
- The after-`j` write on the channel list in 3 of 5 starts, because `j` left the ring off the list.
- That the six Ctrl+Alt+Down steps reached six different servers. The screenshots were not looked at. The keys read
  differed per server, except after-1 servers 3-6, which shared the open key 901943132161.
- Other Discord builds.
- The user's own window size (only 1280x800 headless).
- Why Down did not move on my server 2.
- Waits past +1.3 s with no list update on servers 2-6. Only server 1 had the +5 s and +10 s reads.
- What the 8 px shapes ring.py found after `j` are. They are outside the channel list column.
- The honeypot guard is kept although no honeypot channel was met: B110 made it the rule for any check that
  presses keys in a server's channels.

## First attempt (before B108)

Blocked. Chain A (ring_slot.rs, T39's walk) missed in 5 of 5 starts, so no row key could be read and no write was
made. Checks (1) and (2) need a key, so neither ran. Check (3) has no code on Windows or macOS (F50). Filed B108.

- How it ran: the Oct 15 build, signed in, with B97's probe pasted in (reverted). Command was the same R30 launcher
  with `R30_AREA=t79`. Runs 1 and 2 used a first version of the steps (not kept) and stopped on the first server
  whose keys did not read. Runs 3 to 5 walked six servers, then fell back to the DM list. All missed
  ("T79 server N: MISS" for every server, "T79 DM list keys: open 0, below 0, 2 above 0").
- Miss shape, the same in every start:
  - The static points to a 0x90-byte array (header 0x91, 136 bytes, 17 words).
  - The launcher's replay found no page (pages=0). No entry reached a page with header 0x4070 or 0x4071.
  - The runtime's ringed_row() returned Err(Failed): "ring row: chain A missed (NoPage)".
  - Entries 0 and 1 held the same values in every start. The other entries were small numbers or words that were not
    pointers.
- The ring itself drew normally. ring.py found one ring in the channel list column (x 84-352) at every read.
- vimcord-check printed "passed: no panic, every key had its effect". The launcher logged exit 1, as in T46, T71 and
  B97. Not looked into.
- Cleanup: probe lines reverted, screenshots deleted without viewing, the Discord log /tmp/sunbird-vimcord-check.log
  deleted, git status clean apart from the journal.
- I stopped after 5 starts. R47 saw about a 50% miss rate, so 5 misses in a row is about 3% likely.
