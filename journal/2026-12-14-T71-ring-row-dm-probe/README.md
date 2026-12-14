# T71: next try at R30's skipped checks (ring-row write path, refocus order)

## What I did

- Checked whether Discord Phoenix is logged in now. T41 still asks a person to log in (asked 2026-12-14 00:14, not answered). `~/.claude/ACCESS.md` has no Discord login.
- Ran `VIMCORD_CHECK_AREAS=dm_ring sh scripts/dev-linux.sh vimcord-check` anyway, in case someone had logged in. It exited 1. Discord's own log says `startup: first screen (login) ... screen=login`, so Discord Phoenix is still on its login page. Every step failed: the title did not change and the status bar did not move.
- Deleted the screenshots without opening them (the login page shows a QR login code) and deleted `/tmp/sunbird-vimcord-check.log`.

## Result

Nothing new. T49's findings still stand (`../2026-12-14-T49-ring-row-write-order/README.md`). Live runs in T39 and T31 already covered the write path. The refocus order comes from reading the code only: the refocus Tabs only queue, so the write most likely lands first. vimcord has no ring-row caller today.

## Not verified

- The live R30 probe: a ring-row call in the DM list after G, with the slot read before and after. Discord Phoenix is logged out on this machine, and only a person can log in (QR code or password). T41 is waiting on that login.
- The live timing of the refocus Tabs against the write. Same reason.
