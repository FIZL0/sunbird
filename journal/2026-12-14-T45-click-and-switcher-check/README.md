# T45: run the check R21 skipped: mouse click then Down/Up, and Ctrl+K then Down

## Question

R21 (find which key or action makes Discord's own ring move over channel or DM rows, then diff the heap for it)
skipped its check "mouse click then Down/Up and Ctrl+K then Down". In pass 1 it tried with virtual-pointer.py and
check_keys. The click landed on a channel gear and left the DM list, so nothing could be judged. The check was
queued as R24.

## Result

The check is met by R24 (`../2026-12-10-R24-ring-over-dm-rows/README.md`), run 2026-12-10 in a fresh headless sway
session. Nothing was changed in the product.

- Mouse click on a DM row name (not the right edge, so not the gear): it opened that DM and kept the DM list. No
  ring drew on any row. The ring slot read 1, which means no row ring. Down did nothing visible. Up opened an edit
  box on the user's own last message in that DM. Escape closed it, and nothing was sent. After a click, keys act on
  the message box, not the row ring. After Up the slot read 0x41, and still no ring was drawn.
- Ctrl+K then Down: Down inside the switcher moved to the second result, and Return opened that DM. Afterwards there
  was no ring on any row or on the composer. The slot read 1, and Down did not move a ring over the rows.

So neither a mouse click nor the Ctrl+K switcher puts Discord's own ring on the rows. Only keyboard Down and Up from
the nav rows (and `2`) do, which R24 and T39 cover. This is why vimcord drives the ring with keys and the ring slot
(F47a's `ui.ring-row`, R30) rather than with clicks.

## What I did

- Read the journals of R21, R24 and T44.
- No live redo. T44 ran `vimcord-check` earlier today (2026-12-14) and found Discord Phoenix logged out on this
  machine, on the login page with a QR code. `~/.claude/ACCESS.md` has no Discord login, so a live click test would
  judge nothing.

## Not verified

- A fresh live redo of the click and Ctrl+K tries in this task. Discord Phoenix is logged out on this machine, and
  `~/.claude/ACCESS.md` has no Discord login. The evidence is R24's run of 2026-12-10.
- A mouse click on a server channel row. R24 clicked only DM rows.
- Windows and macOS.
