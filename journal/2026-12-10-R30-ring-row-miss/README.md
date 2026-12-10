# R30: why ring-row does not move a visible ring in vimcord's DM list

## Question

Why did the runtime's `ui.ring-row` call (F47a, chain A in `crates/runtime-desktop/src/ring_slot.rs`) not move a
visible ring in F47b's three live runs?

## Result

Three things, found by replaying chain A on the live process. First, chain A misses on some reads because the
page's malloc chunk header is not constant: its low bits flip as Discord allocates, and `find_slot` and the re-check
in `ring_row` require one exact value, so they report NoPage while the page and slot are correct (fix filed as B84,
mask the flag bits). Second, the slot word is Discord's keyboard focus slot, and a write to it moves the ring only
when Discord next redraws the list, which a key does not always trigger. Third, when the written row is not drawn
(Friends scrolled out of view), Discord cannot step from it and the keys do nothing, and nothing scrolls to it.
So a ring-row call has no use for G or for a scrolled-out row. Vimcord keeps the Down/Up walk.

## What I did

- Headless sway and `vimcord-check` with the same `discord-phoenix` build as R28 (unchanged since 2026-12-07).
- A temporary probe area, `tools/check-r30ring.sh`, sourced through a temporary line in `vimcord-check.sh` (since
  reverted). `tools/launcher.py` is R28's subreaper launcher with a new `chain` command. After each key, `chain`
  replays chain A from `/proc/<pid>/mem` and reports the page, its header, the slot word and the 8 words around it.
  It also reports the ring's pixel position (`tools/ring.py` looks for pixel (0,176,244)).
- Writes went through `/proc/<pid>/mem`, which has the same effect as the runtime's `process_vm_writev`. They did
  not go through the ring-row call itself, so the call's own code path (the Linux write and its page re-check) was
  not exercised.
- Three runs, A, B and C. `probe-output.txt` holds their lines. Two other starts ended early with a Discord crash on
  the first g g (gpui "ArenaRef after its Arena was cleared"). It is unrelated to the probe, so I retried.

## What the probe showed

- Run A: chain A missed on the reads after g g, Return and 2, after one Up, and after Down, and hit at the start, after
  G, and after G, Return and 2. On a miss, the static pointed to a 0x90-byte array (136 bytes of entries). Seven
  entries reached a Z pointer, and only entry 8 reached a page pointer, `0x5620df138d90`; its header read 0x4070. The
  probe's miss line shows only that entry, not where the other six led. A hit needs the header to read 0x4071 (the
  run A probe did not print the header on a hit), and the hits named the same page, 0x5620df138d80, as the miss. So
  the header of one page flipped between 0x4071 and 0x4070 within the run, and the page did not move.
- Runs B and C: every read hit, and the header read 0x4071 every time. The page did not move within either run.
- Run C, list at the top: the ring on Friends read 0x69, and each Down below it read 0x6a, 0x6b, 0x6c and 0x6d (the
  probe did not name the rows). Those ids are consecutive. With the ring on Friends, I wrote 0x6d: the slot held 0x6d for 2 s and the
  ring stayed on Friends, with no key pressed. Moving the pointer over the DM list then drew the ring on the written
  row (y 294 to 337), again with no key. Down went to 0x70 and Up returned to 0x6d.
- Run B, list scrolled down after G and Return, ring on the last DM (slot 0xd1): I wrote 105 (Friends, not drawn).
  The slot read 0x69 for 3 s and the ring did not move. Then Up and Down changed neither the slot nor the ring; both
  stayed at 0x69, with the ring at the same y. Shift+Tab (slot 0xf, no ring drawn) and then Tab (slot back to 0xd1,
  the row Discord had rung) recovered it.

## Findings

1. The header is not constant, so chain A's exact match fails. The low bit is glibc's PREV_INUSE flag, which says
   whether the chunk before this one is in use. It flips as Discord allocates and frees, so `find_slot` and the
   re-check in `ring_row` require exactly 0x4071 and miss a page whose header reads 0x4070. In run A the page and the
   slot were right; only the header differed. Masking the flag bits (header & !7 == 0x4070) fixes it. Filed as B84.
   This is the likely cause of run 1 in F47b (NoPage, the walk ran instead); F47b did not read the header, so it is
   not shown.
2. The slot is the list's keyboard focus, not a separate ring. Down and Up step from the row id in the slot. A write
   moves the ring only when Discord draws the list again. Run C showed this for a pointer move over the list. R28 saw
   it with Down and Up. So the ring moves after a write, but at the next redraw, which a pointer move or a key (one
   that steps the ring) causes. No other trigger was tried. In run B, a second write (105 on a ring at 0x6a, Friends
   visible) also left the ring where it was for 2 s, and the next Down stepped to 0x6a.
3. When the written row is not drawn, the keys do nothing. In run B, Discord could not step from the unmounted
   row, and nothing scrolled to it. Discord also keeps the last rung row apart from the slot. The refocus in
   vimcord (Shift+Tab, then Tab) restores that row into the slot, so a write made before the refocus is overwritten
   by the Tabs. A write made after the refocus is not lost this way. This may explain run 3 in F47b, where a
   successful call was followed by an Up that stepped from Discord's row (a guess; see Not verified).
4. Row ids are Discord's own counters. They are stable within a run for a given row (0xd1 came back after Up and
   Down), but they are not in row order and they differ between runs: the last DM was 0xd1 in run B, the DMs seen in
   run A were 0xb0, and run B started at 0xaf. The word right after the slot grows with each key (0xd3, 0xd4, 0xd5 ...), so
   it looks like a counter. The top rows are consecutive, starting at Friends 0x69 (105) in these runs.

## For a caller: how to learn a row's id

There is no way to compute a row's id. A caller can only learn it by walking to the row with keys and reading the
slot. The runtime has no read call for the slot today. For example, G and then a read gives the last DM's id. That
id stays valid while the list is not rebuilt. Writing it only helps when that row is drawn.

Since the walk that learns the id already rings the row, a ring-row call has no use for G or for a scrolled-out row:
the row must be drawn for the call to work, and nothing scrolls to it. The call can only jump between drawn rows,
which the Ctrl-d style keys already do.

Recommendation: keep the Down/Up walk in vimcord. Do not add a slot-read call. Fix the header mask (B84) anyway, so
the call stops failing with NoPage.

## Not verified

- The ring-row call itself. Writes went through `/proc/<pid>/mem`, and the call's Linux path was not run.
- The order of vimcord's refocus (Shift+Tab, then Tab) relative to the write. I did not rerun F47b's order.
- A server's channel list. Only the DM list was checked.
- Whether the header flips for reasons other than Return opening a DM. It flipped after Return, Up and Down in run A,
  and never in runs B and C.
- Other builds of Discord.
- Whether a cheaper redraw trigger than a pointer move exists. Only a pointer move was tried, not a key.
- Which row each pixel position belongs to. The ring's pixels cannot tell Discord's ring from the open-DM look, so I
  checked the row only from the screenshot of one frame.
- Whether the run 3 result in F47b comes from the Tab restore in finding 3. The likeliest reading is that the refocus
  ran after, or between, the write and the key, but that order was not re-run.
- Everything above was checked on one machine.

## Next

- B84 is filed: mask the header's flag bits in `find_slot` and the re-check in `ring_row`.

## Cleanup

- The screenshots were deleted, since they show chats.
- Discord and sway were ended by `vimcord-check`.
- The `vimcord.wasm` in `~/.local/share/discord-phoenix/sunbird/plugins` is this branch's build, with the walk only
  and no ring-row use.
- The probe line was removed from `vimcord-check.sh`.
