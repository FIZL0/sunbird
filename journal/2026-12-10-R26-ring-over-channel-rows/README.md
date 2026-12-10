# R26: the ring slot over a server's channel list

## Question

Where is the ring slot (the heap word behind the blue row ring) for a server's channel list? R24 found the DM-list
slot, but in a channel list that word holds 1, and 51 small rising words failed a write test.

Correction to carry from R24: DM rows are not 105 + row index. From Quests (0x6d) the first DM row is 0x70, then +2 per
DM row. Only the five nav rows are 105 + index.

Result: not found. Research only, no product change. No screenshot shows the ring on a channel row from a hand-written
value, and no write drew or moved the ring in the server channel list.

## What I did

- Same method as R24 and R21. Tools are in `../2026-12-10-R21-ring-over-rows/tools` and
  `../2026-12-10-R24-ring-over-dm-rows/tools`: `launcher.py` (subreaper), `ctl.py` (peek, poke, snap), `diff2.py`,
  `area.sh.txt`, `drive.sh.txt`.
- Headless sway at 1280x800, `vimcord-check` with a temporary probe area (removed afterwards).
- Reached one server's channel list with `1`, Return, Ctrl+Alt+Down twice. `2` rings the open channel row. Down moves
  the ring one row (34 px).
- Snapshots (about 625 MB each, 82 regions) at three positions: open row, one row down, two rows down. Each position
  twice idle, then Up, then Down+Up.
- `diff2.py` (intersection by address, stable per position, different at all three positions, back to the first value
  after Up) left 23,672 candidate u32 words.
- Write tests: each candidate was written with the value it had two rows down, while the ring stood one row down, then
  restored.
  - 30 words with equal steps (64 or less): no change.
  - 743 rising words across the three positions, values under 65536: no change.
  - 4,618 other words, all values under 65536, any order, written in groups of 40: no change.
  - Float view: 15 words whose three values read as float32 with a constant step. Two of them (303, 337, 371) are a
    34 px row step; the others are 460/500/540, 458/498/538, 0/101/202 and 16/24/32. No change.
  - u64 view: looked for pairs whose second word was stable and snowflake-like (150e6 to 400e6). None among the
    candidates.
  - Later re-test: all 5,361 words with all three values under 65536, and 9,799 float-like words from the other
    candidates, in groups of 40. Each write was followed by Down then Up, so a real slot would show the ring ending two
    rows down instead of one. No change in any group.

## Findings

- No slot found among the 23,672 stable, position-dependent words by this write test.
- Flaw in the early tests: the first ~800 single-word tests, and the 743 and 4,618 groups, forced a repaint with a
  pointer nudge. The nudge did nothing a client sees. `swaymsg seat cursor set` moves no pointer on the headless seat
  (it has none; see `scripts/dev-linux/virtual-pointer.py`), and a virtual-pointer move gave no visible hover change in
  the channel list. Those tests could only have shown a slot if Discord repainted by itself. Only the later Down-then-Up
  tests are valid, and they cover the 5,361 small words and the 9,799 float-like words.
- Hypothesis: the channel list's ring may not be driven by one persistent word. It could be a row id, a widget handle
  pointer, or state held in a GPUI entity. Or the stored value is a type this diff did not cover (u64 ids, pointers).

## Not verified

- That the write-then-Down-Up trigger detects a real slot. No positive control ran in this run.
- The remaining ~8,500 large non-float words, and 8-byte values.
- A different server, or a folder.
- Whether the slot exists in another run.
- Windows and macOS.
- The brief's other routes: a diff with more positions and larger steps (only three positions one row apart were used), and a diff of a snapshot before and after pressing key 2. Not run for lack of time after the write tests.
- Writing a slot "after j" and looking for the ring on the row (the tests wrote with the ring one row down, and the trigger was Down then Up).
- The filter kept only words that return to their first value after Up. If Up at the open row moves the ring, that filter could have dropped the real slot; I did not record how Up behaved there.
- Whether the pointer nudge is a valid repaint trigger.

## Next ideas

- A positive control first: find the DM slot again in the same run and confirm the Down-then-Up trigger detects it.
- Diff a pointer-sized (u64) view, or diff the pointer targets, and try the remaining large words.
- Check whether vimcord can simply not need the slot.

## Cleanup

- Heap snapshots (about 5 GB) and screenshots were deleted. The screenshots showed the account's chats. No screenshots
  are committed.
- The probe source line was removed from `vimcord-check.sh`, which matches main.
- Headless sway and Discord were ended. Discord needed `kill -9` after the check had exited.
