# T46: run the check R24 skipped: the ring slot in a server channel list

## Question

R24 (test the row ring slot found in R21 over DM rows and a server channel list) skipped its check "ring slot in a
server channel list". R24's heap diff found no slot there, so it never ran the test of writing the slot after `j`
opens the next channel.

## Result

Blocked: Discord Phoenix on this machine is logged out, so no live run is possible. The earlier evidence covers part of
the check:

- T39 (`../2026-12-11-T39-ring-row-channel-list/README.md`, 2026-12-11) found the slot on a server's channel list.
  `ui.ring-row` reached it at the same address as the DM list's slot in the same run, and the written id held. The
  ring moved to the written row only at the next Down, not on the write alone (R30's redraw finding).
- Still open: the `j`-then-write step. In T39, after `j` opened the next channel, a write of a row that was not the
  newly opened one left the slot at 9 with no ring drawn. Nobody has written the newly opened row's id after `j` on a
  channel list.

## What I did

- Read the journals of R24, T39 and T44.
- Ran `VIMCORD_CHECK_AREAS=dm_ring sh scripts/dev-linux.sh vimcord-check` on 2026-12-14 to see whether a live run is
  possible. Discord Phoenix opened on its login page ("Welcome back!", email and password fields, QR code). Every
  step failed: Ctrl+K Return opened no channel, `1` and `2` left the status bar as it was, 6 `j` opened no DM.
- The banner reads "This build expires in 6 days" (about 2026-12-20).
- Deleted the screenshots (the QR code is a login code) and the Discord log.
- Changed no code.

## Not verified

- The whole live check: the slot on a server channel list in this run, and writing the newly opened row's id after
  `j` there. Discord Phoenix is logged out on this machine, and `~/.claude/ACCESS.md` has no Discord login. T41
  already asks the person to log in.
- Other servers, Windows and macOS.
