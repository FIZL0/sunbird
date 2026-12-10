# F47b: vimcord puts the list's ring on a row with ui.ring-row

Result: not possible yet. The runtime's `ring-row` call (F47a) did not move a ring a person could see in any of three
live runs, so vimcord keeps the Down/Up walk for G and g g. No product change landed from this task.

## What I did

- Looked for row ids vimcord can name. The only one known is Friends (105), the DM list's first row, which is where
  g g goes. The last DM's id (for G) is Discord's own number (such as 0x14094). Vimcord has no way to read it, since
  the runtime has no call to read the ring slot. A server's rows have numbers of their own (0x91 to 0xad in R27).
  Writing a number that is no row's took the ring off the rows (R27 (d)).
- Telling the DM list from a server's list: `current-place-names` gives a channel name and no server name for a DM.
  `current-place` gives no server id on desktop (`Platform::here` sets `guild: None`).
- Built (commit c5eb892, then reverted):
  - In `dm_list_walk.rs`: `FRIENDS_ROW`, `dm_open(channel_named, guild_named)`, `named_row(walk, dm_open)` (Friends
    for g g in a DM, else none), and `ring_or_walk(walk, dm_open, ring_row)`. The last one gives back the walk still
    to run, so a failed call walks.
  - `press.rs` called it in place of `start_walk`.
  - Three unit tests: Friends is named and rung with no walk; a failed call falls back to the walk; G, a server's
    list and no names all walk without the call. They passed.
- Ran live checks: `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check`, headless sway, the same
  `discord-phoenix` build as R28 and F47a (unchanged since 2026-12-07).

## What the live runs showed

1. Run 1: g g in the DM list, after G and Return opened the last DM. The call returned `failed`: "chain A missed
   (NoPage)". Vimcord walked Up instead, and the whole area passed. So the fallback works live.
2. Run 2: a temporary diagnostic log, printed only on a miss, was added to `ring_slot.rs` (removed, never
   committed). The chain hit this time, so it did not print; vimcord's own line "ring put on row 105 by the ring-row
   call" did. But the ring did not
   show: 0 pixels changed, and the wheel still scrolled the list (it was still at its bottom after G). Friends was not
   drawn, and the list did not scroll to it. This is what B75 saw with Home.
3. Run 3: one Up was added after a successful call (temporary). This was the first g g of the DM steps, with a DM
   open. The call returned Ok. The screenshot showed the ring one row above the open DM, near the list's bottom. So
   the Up stepped from the row Discord had rung, not from Friends: the write seemed to have no effect (whether
   Discord rang its row again after the write was not checked). Return then did not open Friends.

The earlier stage of run 3 failed for an unrelated reason. Run 2 also had an unrelated failure: 'hold k for 2 s in the
servers pane' changed 11 times (12 needed) at load 25, a load flake in a step that runs before these.

## Findings

- A guess, from one comparison: a write may only show when the written row is drawn. F47a's check wrote Shop, near
  the top with the list at its top. g g after G needs Friends, which is scrolled out of view, and in run 2 the list
  did not scroll. Run 3 points the other way (the Up stepped from the old row, as if the slot never changed), which
  drawing cannot explain.
- Chain A is not steady within a run. It missed once (NoPage). In run 3 it found a page and the call returned Ok, but
  the ring did not follow. The page it found may not be the list's live slot then (R28 never checked whether the
  page moves within a run). Or Discord may have rung its row again after the write: the refocus's Shift+Tab, Tab
  runs just before. This was not checked.
- So `ring-row` cannot stand in for the walk yet, even with the fallback. Its errors are not the only way it fails:
  it can return Ok and move nothing.

## Not verified

- Why the chain missed in run 1, and why the Ok write in run 3 did nothing. The diagnostic log never ran on a miss,
  and the slot was not read back after the write. That needs the runtime (`crates/runtime-desktop/src/ring_slot.rs`),
  outside this task's files. Filed as a follow-up.
- G through the call: vimcord has no way to learn the last DM's row id.
- A server's channel list through the call: not wired, since vimcord cannot name a server's rows.

## Cleanup

- The screenshots of all three runs were deleted (they showed chats). Run 3's temporary vimcord.wasm in
  `~/.local/share/discord-phoenix/sunbird/plugins` was replaced with a clean pack of this branch (the walk only).
