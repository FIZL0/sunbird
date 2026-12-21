# B175: vimcord-check sees the quick switcher on Discord 2.0.101652

vimcord-check failed with "the quick switcher is not open" on Discord 2.0.101652. The switcher was open, but its panel is a different color on that build, so the look did not match.

## What I did

- check-switcher.sh, check_switcher_open: now matches the top of the panel's frame. That is a 38,38,38 border row 680 px wide, then 8 rows on end of its fill (29,29,29 or 20,20,20), with that border at both sides. The look is 684 px wide instead of 680, and the widths have 2 px of give, for odd window widths.
- New offline test scripts/dev-linux/check-switcher-look-test.sh: both builds' panels, closed screens, a failed capture, and an odd window.

## Cause

Measured on screenshots at 1280x800, system24. The panel has the same place and frame on both builds (x 300 to 979, border row at y 213). Its fill is 29,29,29 on 2.0.100825 and 20,20,20 on 2.0.101652. The old rule wanted 600 px of 29,29,29, so it never matched the newer build.

## Why not just add the second color

20,20,20 is also the messages pane's background. With the switcher closed, 2.0.100825 had runs of it up to 591 px in that place, 9 px short of the old rule's 600. A closed switcher read as open would let Return send a draft.

## Before (main's code)

- Live: `VIMCORD_CHECK_AREAS=list_hold DISCORD_APP=<2.0.101652>/bin/discord-phoenix LIBDISCORD_DATA_DIR=<copy of the data folder> sh scripts/dev-linux.sh vimcord-check` failed with "FAIL: 'open a channel (Ctrl+K Return)': the quick switcher is not open (saw 'nothing'), so it is not done: the check stops", exit 1.
- The new test, run with main's check-switcher.sh, failed with "FAIL: 'panel of 2.0.101652' reads as '', not 'open'", and the same for the odd window. The 2.0.100825 cases passed.

## After (this branch)

- check-switcher-look-test passes, and so do the other 16 check-*-test.sh.
- Live on 2.0.101652 with `VIMCORD_CHECK_AREAS=switcher`: the channel opening and the whole switcher area passed, exit 0.
- Replayed over the 35 saved real screenshots (18 on 2.0.101652, 17 on 2.0.100825): open and closed read right in every one.

- Live on 2.0.100825 with `VIMCORD_CHECK_AREAS=switcher`: passed, exit 0.
- Live on 2.0.101652 in windows 1281x1200 and 1281x700 (`VIMCORD_CHECK_AREAS=list_hold`): the channel opening passed in both, so an odd width and both ends of B159a's heights work.

## Seen beside it

- The panels area on 2.0.101652 gets past the channel opening and then fails: no search box found, and Discord settings not seen. Filed as B177.
- The 1281x1200 run failed later, in list_hold: "G after the held j ... moved the ring, so the hold left it short of the list's end", at load 121 on 16 cores. The same step passed in the 1281x700 run at load 2. Not looked into: 2.0.101652 also has no ring layout yet (B174).

The data folder copies, the logs and the screenshots (private chats) were deleted. The installed Discord and the real data folder were not changed.

## Not verified

- shellcheck is not installed here, so the scripts were only run.
- The other areas on 2.0.101652 (all but switcher, panels and list_hold) were not run.
