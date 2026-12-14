# T64: T51's skipped check, the servers holds with the stand-in icon at load 20-40

## Second session (2026-12-14, 13:53-14:20)

Result: the servers holds pass with the stand-in icon learned and left out, at load 17-21 (just under 20-40). The earlier failures (T51) were at load 42-62.

- T41 was answered. The person signed Discord Phoenix in. T74 made `vimcord-check` use the person's data folder (~/.local/share/discord-phoenix) and say whether Discord is signed in.
- I waited for the 1-minute load to drop under 36. It was 72 at 13:3x and reached 33 at 13:53.
- Run 1 (13:54): `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check release`. As soon as the headless sway came up (wayland-2), I started T51's stand-in icon in it. Discord was signed in.
- The check logged "the server list changes by itself on 2704 pixels, left out of the holds" twice, once before each hold. The stand-in was seen and left out.
- Hold j in the servers pane: 19 changes in 19 polls, the first 659 ms after the press. Longest stand-still 69 ms. 0 changes after release. Load 18.19. After it, G: the hold reached the end.
- Hold k in the servers pane: 17 changes in 17 polls. Longest stand-still 98 ms. 0 changes after release. Load 16.72. After it, g g: the hold reached the end.
- The whole list_hold area passed: "vimcord-check passed: no panic, every key had its effect", exit 0. It covered the servers jumps, the DM list G, g g and Ctrl-d, the channels pane holds, and a server's channel list jumps.
- Load (1-minute average, logged every 30 s): 28 at 13:54, then 17.4-21.2 from 13:54:31 to 13:59:31. The holds ran at about 17-18, just under the 20-40 range the task named. Most of the run was at 19-21.
- I deleted the run 1 screenshots unopened.
- Run 2, to get the holds inside 20-40: I started 10 busy loops (14 minutes each) to lift the load. The first try found another slot's check holding the lock, then a Discord still running. I retried. By then other sessions had lifted the load to 118. The retry failed at once: "FAIL: Discord Phoenix is signed out (its login screen came up)". Discord Phoenix signed out between 14:00 and about 14:10 on the person's data folder. What signed it out is not known. It was not run 1, which ended signed in and passing. No more runs could be made.
- No code or script change.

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
- This session's run was blocked until T41 landed (the second session above ran after it). No code or script change was made.

## Not verified

- The holds at load 20-40 exactly. They ran at 17-18. A second run to lift the load into range
  could not run, because Discord Phoenix was signed out again (login screen) at about 14:10. Only
  a person can fix that.
- A real animated server icon. Only the stand-in was used.
