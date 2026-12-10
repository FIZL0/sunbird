# R24: the row ring over DM rows and a server channel list

## Question

Does the ring slot from R21 also drive the ring over DM rows and over a server's channel list? Redo the mouse click
then Down and Up, and Ctrl+K then Down.

Result: partial. The ring moves over DM rows when the slot is written, but the slot's offset changed between runs and
the server channel list has no slot yet. Mouse click and Ctrl+K both left the ring off the rows. Research only, no
product change.

## What I did

- Method as in R21: `launcher.py` (subreaper) runs `vimcord-check` under headless sway at 1280x800, with peek and poke
  on `/proc/pid/mem`. The ring colour is pixel (0,176,244). I read the ring's row from screenshots at x=86 (rows) and
  at the composer.
- `tools/area.sh.txt` is the temporary probe area: a command loop that reads `next.sh`. `tools/drive.sh.txt` sends the keys.
  The other tools (`launcher.py`, `ctl.py`, `diff2.py`) are in `../2026-12-10-R21-ring-over-rows/tools/`.
- Diff: three positions (Friends, Message Requests, Nitro), two idle snapshots each, then Up and Down+Up. That gave 12
  candidate words holding 105, 106 and 107. Writing 108 to each, only the u32 at `[heap]+0xBF58FC` moved the ring to
  Shop. The others were copies or mirrors of it.

## Findings

- The offset is not stable. R21's `[heap]+0xe5522c` read 0 in this run. The R24 slot is at `[heap]+0xBF58FC`. Each run
  needs its own diff. The slot address stayed valid for the whole run, including after switching to a server and back.
- Down past Quests into the DM rows: Friends 0x69, Message Requests 0x6a, Nitro 0x6b, Shop 0x6c, Quests 0x6d, then DM
  row 1 0x70, row 2 0x72, row 3 0x74, row 4 0x76. So the first DM row is +3 from Quests, then +2 per row. The ring
  followed on screen each time.
- Hand-written values: writing 0x70, 0x72 and 0x74 drew the ring on that DM row after a pointer nudge (see
  `dm-row1-hand-written-0x70.png` and `dm-row3-hand-written-0x74.png`). Writing 0x78 drew it on the fifth DM row, and
  0x6d on Quests. Up after 0x78 went to 0x76.
- `j` test: with the ring on Friends (0x69 after `2`), `j` opened the third DM and the ring moved to the composer
  (slot 1). Writing 0x74 (that row) drew the ring on the open row and removed it from the composer
  (`after-j-hand-written-0x74-row-not-composer.png` against `after-j-ring-on-composer.png`). Down then went to 0x76.
  So the ring can be drawn on the row after `j` by writing the slot. That is a hack on one binary's heap, not a plan.
- The value 1 means no row ring. It was the slot when the ring was on the composer, after Return on a DM row, after a
  mouse click on a row, and after Ctrl+K then Return. Other values seen with no ring drawn: 0x9a (after `2` from the Home page, where the Friends page opened and no ring drew) and 0x41 (after Up following a mouse click).
- The brief's "105 + row index" holds for the five nav rows only; DM rows go 0x70, 0x72, 0x74, 0x76 as above.
- Ctrl+K then Down: Down inside the switcher moved to the second result and Return opened it (what was judged); Down after it closed moved no row ring.
- Server channel list (one server, reached by Ctrl+Alt+Down from Favorites): `2` rings the open channel row, and Down
  moves the ring one row (34 px). The DM slot stayed at 1 there, and writing 0x69 to 0x70 into it moved nothing. A
  second diff found 11 consecutive-step words and 51 small rising integers. Writing the next-row value to each of the 51
  moved nothing. Slot not found. Discord once rewrote a written 0x6e as 9.
- Mouse click on a DM row name (not the right edge): it opened that DM and kept the DM list. No ring drew on any row,
  and the slot was 1. Down did nothing visible. Up opened an edit box on my own last message in that DM. Escape closed
  it and nothing was sent. After a click, the keys act on the message box, not on the row ring.
- Ctrl+K, Down, Return opened another DM from the switcher. Afterwards there was no ring on any row or on the composer,
  the slot was 1, and Down did not move a ring over the rows.
- A hand-written slot value redraws only after a pointer nudge or a key press.

## Not verified

- The server channel list slot (not found, so the `j`-then-write test was not run there).
- Whether the +3 then +2 steps hold with a different number of DM rows or with the DM header collapsed.
- Windows and macOS.
- Offsets across runs: R21 `0xe5522c` and R24 `0xBF58FC` differ.
- The 58 positional words from R19a1 have still not been retested.

## Cleanup

- Heap snapshots (several GB) and full screenshots were deleted. Full screenshots showed private chats. The committed
  pictures keep only the ring and the five public nav rows. Chat content is blanked.
- The probe's source line was removed from `vimcord-check.sh`, which matches main again.
- Headless sway and Discord were ended.
