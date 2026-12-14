# T44: run the check R21 skipped: the ring over DM rows and server channel rows

## Question

R21 (find which key or action makes Discord's own ring move over channel or DM rows, then diff the heap for it)
skipped its check "ring over DM rows and server channel rows". It pressed Down only over the nav rows above the DM
list, and the session ended. The check was queued as R24.

## Result

The check is met by R24 (`../2026-12-10-R24-ring-over-dm-rows/README.md`), run 2026-12-10. Nothing was changed in
the product.

- DM rows: in R24, Down past Quests moved Discord's own ring into the DM rows. The ring followed on screen each
  time. Slot values: Friends 0x69 to Quests 0x6d, then DM row 1 0x70, row 2 0x72, row 3 0x74, row 4 0x76.
  Hand-written values drew the ring on DM rows. Screenshots (chat content blanked):
  - `../2026-12-10-R24-ring-over-dm-rows/dm-row1-hand-written-0x70.png`
  - `../2026-12-10-R24-ring-over-dm-rows/dm-row3-hand-written-0x74.png`
- Server channel rows: in R24, in one server's channel list (reached by Ctrl+Alt+Down from Favorites), `2` put
  the ring on the open channel row, and Down moved the ring one row (34 px). So the ring does move over server
  channel rows.
- R24's heap diff did not find the slot there: writing values into the DM slot moved nothing, and neither did 51
  candidate words. T39 (`../2026-12-11-T39-ring-row-channel-list/README.md`) later answered this. On a server's
  channel list, `ui.ring-row` found the slot at the same address as the DM list's slot in the same run, and the
  written id held. But the ring moved to it only at the next Down, not on the write alone.
- F47a's `ui.ring-row` (`crates/runtime-desktop/src/ring_slot.rs`) writes the slot through a pointer chain. R30
  (`../2026-12-10-R30-ring-row-miss/README.md`) found that a write is drawn only at Discord's next redraw, so vimcord
  keeps walking the rows with Down and Up.

## What I did

- Read the journals of R21, R24, T39, R30, T41, T42 and T43.
- Ran `VIMCORD_CHECK_AREAS=dm_ring sh scripts/dev-linux.sh vimcord-check` on 2026-12-14 to see whether a live redo
  is possible.

## Live run

- Discord Phoenix opened on its login page: "Welcome back!", with the email and password fields and a QR code. It
  is still logged out, as T41, T42 and T43 found earlier the same day.
- Every step failed. Opening a channel (Ctrl+K Return) left the title as it was. `1` and `2` left the status bar as
  it was. 6 `j` opened no DM.
- The banner reads "This build expires in 6 days", so the build expires about 2026-12-20.
- I deleted the screenshots afterwards, because the QR code is a login code.
- The installed vimcord.wasm is a build of this branch. This branch's own commit changes only this journal.

## Not verified

- A fresh live redo of Down over DM rows and server channel rows in this task. Discord Phoenix is logged out on this
  machine, and `~/.claude/ACCESS.md` has no Discord login. The evidence is R24's run of 2026-12-10.
- A screenshot of a written slot ringing a server channel row on its own. R24 found no slot there; T39 found it,
  but the ring moved only at the next Down.
- Windows and macOS.
