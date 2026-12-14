# B97: ring-row wrote a bare row id, but Discord's row key is a kind and an id

## Cause

- The ring slot (ring_slot.rs, chain A, page + 0x3fdc) holds the ringed row's id. The 4 bytes just before it hold the row's kind.
- Discord's row key is the 8 bytes from there: kind in the low half, id in the high half.
- The word after the id counts up on every ring move (0x172, 0x173, ...).
- Run 3 (DM list, this build, signed in with `LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix`):
  - Friends read kind 3, id 0x1.
  - Message Requests read kind 1, id 0x60.
  - The next rows read kind 1, ids 0x61, 0x62, 0x63.
- ring-row wrote only the id. From Friends, that made kind 3 with Message Requests' id, a key that names no row. So the ring vanished. This is T41's bug.
- Ids are handed out per start too. T71 saw Friends at 0x1 in one start and 0x80 in the next. R30 had 0x69. So T41's fixed 106 and 108 were not rows either.
- T71's guess was only half of it. Even a real id read in the same start (Message Requests' 0x60) made the ring vanish, because the kind stayed 3.
- When the kind already matched (row 4's id 0x62 written while the kind word was 1), the ring moved there.

## Before (main's code, run 3)

- Check: R30's launcher (`journal/2026-12-10-R30-ring-row-miss/tools/launcher.py`, with `R30_AREA=b97`) reads chain A from /proc. ring.py finds the ring pixels (0,176,244) at 1280x800.
- A temporary probe thread in ring_slot.rs called `ring_row(<n>)` when a file appeared. `tools/check-b97.sh` ran the steps. `B97_MODE=id` is run 3's mode: the bare id read from the slot.
- From Friends (ring y 182-225, slot 0x1, kind 3), `ring_row(96)` (Message Requests' id this start) returned Ok.
  - The slot read 0x60, but the ring stayed drawn on Friends at +0.3 s and +1.3 s.
  - A pointer move over the list then set the slot to 0xa, and the ring vanished. Down did not bring it back.
  - This is the bug as T41 saw it.
- `ring_row(106)` (T41's id) from Friends did the same: Ok, slot 0x6a, ring gone after the pointer move.
- `ring_row(98)` written when the kind word was already 1: after the pointer move the ring drew on row 4 (y 302-345). Down moved it to row 5 (y 342-385).

## Fix

- ring_slot.rs: the row key is read and written as one 8-byte word at the slot minus 4 (`KIND_BEFORE_ID`).
  - New `ringed_row()` reads the ringed row's key.
  - `ring_row(key: u64)` writes it. It returns `invalid` when the key has no id.
  - Both use the new `live_slot()` walk.
- wit/ui.wit:
  - New `ringed-row: func() -> result<u64, ui-error>`.
  - `ring-row` now takes `key: u64`, as `ringed-row` read it in the same start.
  - The docs no longer list fixed ids. They said Friends is 105 and Message Requests 106, which led T41 to write 106.
- Plumbed through crates/runtime/src/platform.rs, crates/runtime/src/wasm/imports.rs and crates/runtime-desktop/src/lib.rs.
- No plugin calls ring-row yet, so the type change breaks no caller. The installed vimcord.wasm imports neither call (no "ring-row" string in it).
- Unit tests in ring_slot_tests.rs:
  - The key is the kind word, then the id word.
  - A key with no id names no row.

## After (the fix, run 5)

- Same launcher, `B97_MODE=key`. The probe read each row's key with `ringed_row()` as the ring stood on it, in the same start:
  - Friends `0x1_00000003`.
  - Message Requests `0x60_00000001`.
  - Row 4 `0x62_00000001`.
- From Friends, `ring_row(0x60_00000001)` returned Ok. The slot read 0x60.
  - The ring stayed drawn on Friends until the list's next update.
  - After a pointer move over the list, it drew on Message Requests at y 222-265, the check's target. It stayed there after the pointer left.
  - Down moved it to the next row (y 262-305, id 0x61).
- From Friends, `ring_row(0x62_00000001)`: the ring drew on row 4 (y 302-345) after the pointer move. Down moved it to row 5 (y 342-385).
- vimcord-check printed "passed: no panic, every key had its effect".
- The launcher logged exit 1 anyway, as in T71. Not looked into.

## Other runs

- Runs 1 and 2: chain A found no page when the first read came right after `g g` with Friends open. Seven array entries reached a Z, and none was a page pointer.
- Run 3 read first right after "2", then G, Return, 2. Chain A held for the whole run, also after `g g`. Not understood.
- When chain A finds no page, `ring_row` returns `failed`, as designed.
- Run 4: the check saw Discord's login screen and stopped ("signed out").
- Run 5, started right after with nothing changed, was signed in.
- Cleanup:
  - The probe (the ring_slot.rs thread, its start in lib.rs, the source line in scripts/dev-linux/vimcord-check.sh) was removed before the commit.
  - Run folders with screenshots and logs were deleted unopened. The check logs' text lines are quoted here.

## For a caller (next)

- Read a row's key with `ringed-row` while the ring is on that row, in the same start. Then give that key to `ring-row`.
- Never keep a key across starts.
- The ring draws at the list's next update: a pointer move over the list, or a Down or Up. It does not draw within a second by itself.
- T71's note on refocus Tabs still applies. Write after they are drained.

## Not verified

- A server's channel list. Only the DM list was checked. Its rows likely use other kinds.
- Whether the ring draws without any update after the write. In both runs it stayed on Friends for 1.3 s, until the pointer moved.
  - Not tried: a Down right after the write, without a pointer move. The "after Down" reads came after the pointer move.
- Through a plugin. The probe called ring_slot's functions on its own thread, not through the wasm `ui` import. The import is two thin calls (imports.rs, platform.rs). T71 showed the write path through the plugin works.
- Why runs 1 and 2 missed chain A.
