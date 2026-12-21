# T69: ring-row read on Discord's next build

Outcome: done. The ring-row read failed on Discord's next build, 2.0.101321, as expected, with no crash. Chain A's static on it is 0x18cecc20 (R28's `graph.py` did not show it; this task's `paths.py` did), and the ring page's size and slot are measured. With them in a temporary layout, the ring-row read worked in 3 of 3 starts: chain A hit in 1, and the heap scan found the page in the other 2. No product code changed; B131 adds the layout.

## Question

T48 (`../2026-12-14-T48-ring-slot-chain-checks/README.md`) left one check: chain A on another Discord build. T69 is to run a `ring-row` read once Discord's next build lands (the current one expires about 2026-12-20) and Discord is logged in. Expect the walk to fail, then recover chain A's static with R28's `tools/graph.py`.

## Result

- 2026-12-14: parked (same build, logged out). The installed build was still R28's and Discord was logged out, so no run was made.
- 2026-12-21: Discord is signed in again. The installed build is still R28's (g66c2368, `~/.local/opt/discord-phoenix/bin/discord-phoenix`, sha256 8eccb060f0b9751f2d7f814481c3661d9c30c1acd33c973aecde1b84ad7771df). Discord's updater had staged the next build at `~/.local/opt/discord-phoenix.update/2.0.101321` (bin/discord-phoenix sha256 ab5935e07cdff9e493d915af485018e8e1c0ec574a42cc726619ba39a3c28ba6, GNU build ID 26e9f236452a9e7954f29fdb326c02c4d29ada31).
- The ring-row read on 2.0.101321 with main's code failed as expected: "ring row: chain A missed (NoChain), and so did the heap scan (NoPage) over 37 MB in 17.5 ms". No crash.
- The page was found on this build, a write control showed Discord steps from the written row, and one static, with chain A's shape and two possible last hops, is shared by 4 starts (see Numbers).

## What I did

- Ran headless vimcord-check under R30's `launcher.py` on scratch copies of the build and of the data folder, with main's code first. Each run was held open by `tools/check-t69.sh`.
- Took heap and anonymous-memory snapshots with the ring on three rows, then wrote a key to the slot from outside (write control).
- Found the page with `stable2.py` and `where.py`, and replayed the heap scan with `scan_snap.py` (all three in B124's `tools/`) on all 7 snapshots.
- Ran R28's `graph.py` on one start, and `tools/paths.py` on four to keep only the paths that every start shares.
- Ran product checks with a temporary Layout in `ring_slot.rs` (starts 5 to 7 with a wrong offset, 8 to 10 with the right one), then reverted it.

Tools in `tools/`:
- `check-t69.sh`: holds the check open for outside keys and snapshots.
- `drive.sh`: sends keys to the check.
- `save_start.py`: saves one start's snapshots.
- `paths.py`: lists the paths of up to 4 reads and intersects starts. It follows at most 4000 sources per object, so it can leave a path out.
- `starts.sh`: runs the starts in sequence.

## Numbers

Page on 2.0.101321:
- malloc chunk size 0x4180; slot at user+0x40d4 (0x9c before the chunk's end); kind word just before the id. Rows read kind/id 3/1, 1/0x71, 1/0x72 in the snapshots, and 1/0x73 in the write control.
- Found by `stable2.py` and `where.py` from 5 of the 7 snapshots, on 3 ring rows.
- `scan_snap.py` finds exactly 1 page with a key in all 7 snapshots (1 or 2 chunks of that size).
- The word at slot-0x14 (page+0x40c0) is 0x988b8ddfb4a22f65 in all 4 saved starts, the same word B124 saw on 2.0.1, so it may be the signature.

Write control:
- Ring on id 0x73 (y 302). Wrote key 1/0x71 to the slot; no ring move on the write alone after about 1 s.
- Down then put the ring on 0x72 (y 262), and the slot read 0x72. So Discord steps from the written row.

Chain A's static:
- R28's `graph.py` on one start gave 69 binary-rooted paths, but chain A was not among its 5 shortest (it keeps one path per object).
- Over 4 separate starts (142, 16, 1162, 1039 paths), `paths.py` leaves one static, in chain A's shape: 0x18cecc20 from the load base, array entry 8 (offset 0x40), entry_next 0x1480 (5248, unchanged), page_pointer 0x1938 (6456; was 6440 in R28's run), landing at page+0x10.
- A second last hop, 0x2048 (8264), also survived all 4 starts. 0x1938 was taken as it is the closest to R28's.

Product check (temporary Layout with the values above, not kept), blind starts 8 to 10, G then g g in the DM list:
- Start 8: chain A missed (NoPage; entry 8's Z was 0x15877, no pointer), the heap scan found the page (39 MB, 6.4 ms).
- Start 9: chain A missed (NoPage; entry 8's Z was 0), the heap scan found the page (45 MB, 12.1 ms).
- Start 10: chain A hit (no miss line in the log).
- In all three the walks followed the ring: "walked Down: 24 steps ... 21 of its batches moved the ring ... (0 reads failed)", "walked Up: 14 steps ... 11 of its batches moved the ring ... (0 reads failed)".
- A miss in some starts is what B108 saw on the old build (7 of 16 starts).

## Tried and failed

- Driving by a first pass of Down from the top row: the first Down left the ring at the same row, so snapshots p0 and p1 are the same row and were not used as separate rows.

- Starts 5 to 7 used page_pointer 6464, a wrong conversion of 0x1938 (6456), found in the review. Chain A missed in all three, which says nothing about the chain. The heap scan found the page in all three (12.3, 20.8 and 12.0 ms) and the walks followed the ring.

## Cleanup

- Scratch copies of the build and the data folder, snapshots, screenshots and logs were deleted (they show private chats).
- The temporary source line in `scripts/dev-linux/vimcord-check.sh` and the temporary layout in `crates/runtime-desktop/src/ring_slot.rs` were reverted.
- The installed Discord and its data folder were not touched.

## Not verified

- The server channel lists on this build (DM list only).
- Writes through `ring_row` itself: the control wrote through `/proc/<pid>/mem`; the walks use the read.
- Why chain A misses in some starts, and how often on this build (2 of 3 through the runtime, 0 of 4 in the snapshots).
- Windows and macOS (Linux only).
- Sunbird itself does not support 2.0.101321 yet: at start it logs build_expiry, message, user_panel, window_dispatch and other features as failed.

## Next

Follow-up task B131 adds the layout to `crates/runtime-desktop/src/ring_slot.rs`, and may give 2.0.1's layout the shared signature word.
