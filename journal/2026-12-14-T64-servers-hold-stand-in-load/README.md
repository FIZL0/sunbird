# T64: T51's skipped check, the servers holds with the stand-in icon at load 20-40

## What I did

- Ran `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check release` once on
  2026-12-14 (02:02-02:17). It waited about 2 minutes for another slot's check to free the lock.
  When the headless sway came up (wayland-2), I started T51's stand-in icon
  (`journal/2026-12-11-T51-servers-hold-animated-icon/blink.py`) in it. 1-minute load was 22 when
  the check started, then 5-21: inside the 20-40 range at the start, below it later.
- The stand-in was seen: the check logged "the server list changes by itself on 2704 pixels, left
  out of the holds" twice, as in T51.
- Every step failed (10 FAILs, exit 1): Ctrl+K Return left the title as it was, no ring moved, the
  status bar never changed, vimcord logged no end of the g g walk. Discord's log says
  `startup: first screen (login) ... screen=login`: Discord Phoenix is still logged out on this
  machine, as T54 and T71 found earlier today.
- Deleted the screenshots unopened (the login page shows a QR login code). Left
  /tmp/sunbird-vimcord-check.log alone: other slots' checks share that path and may be writing it.

## Findings

- The servers holds cannot be run while Discord Phoenix is logged out: the servers pane has no
  servers to hold j or k over. T41 asks a person to log in (asked 2026-12-14 00:14, not answered).
- This task is blocked until T41 lands. No code or script change was made.

## Not verified

- The servers holds with the stand-in icon at load 20-40: Discord Phoenix is logged out, so the
  holds ran over the login page. Only a person can log in (QR code or password).
