# B160: vimcord-check leaves no private pictures behind

Result: fixed. vimcord-check keeps no picture of settings, and its own folder is gone after each run. Each step's normal screenshot is still kept to look at.

Why it matters: vimcord-check could keep pictures of the account's email and phone, and of the DM list and channels (audit R74a, S5).

Task: close the leak from audit R74a (S5). When settings did not close, the later steps pictured them and kept the pictures. A check that ended early left its pictures of the DM list and channels in its own folder in /tmp, and did not say so.

## Before the fix

On main, `sh scripts/dev-linux/check-shots-cleanup-test.sh` (new, offline, stand-in pictures, run against main's scripts) fails 10 of its expectations. These lines show the failures:

```
FAIL: settings stuck: the check ends there: wanted 1 0, got 1 1
FAIL: settings stuck: pictures of settings: wanted 0, got 1
FAIL: interrupted at settings: pictures of settings: wanted 0, got 1
FAIL: an area that exits: CHECK_DIR: wanted gone, got left
```

After the fix the same test passes, all expectations.

## Change

1. scripts/dev-linux/check-panels.sh:
   - New check_settings_steps. It also runs alone with VIMCORD_CHECK_AREAS=settings.
   - It compares the channel list's pictures from before settings, with settings open, and after Escape.
   - The check ends (exit 1) when settings did not show in time (they may open late), stay open, or it cannot tell.
   - A changed screen alone is not enough. One Escape may only change the page.
   - Screenshot names are noted before each settings step. check_private_drop deletes them, also from the exit trap, before the wait for Discord to quit.
2. scripts/dev-linux/vimcord-check.sh:
   - vimcord_check_drop_dir deletes all the check's files in CHECK_DIR, and the folder.
   - It keeps only a plugins.json that the collapse area could not put back. It says where, when the folder stays.

## Fixed after the spec review

- Settings that open after the comparison were still pictured. Fixed, with a test case ("late").

## Tests

- Offline: scripts/dev-linux/check-shots-cleanup-test.sh passes, all expectations.
- Other scripts/dev-linux/*-test.sh pass.
- Live, Discord in the headless sway, with VIMCORD_CHECK_AREAS=settings:
  - Normal run: passes, and says "settings closed: the channel list shows again". This was on the code before the review fix.
  - A stand-in wtype that drops every Escape: exit 1, and says "Discord settings are still open after Escape". Only the first step's channel screenshot is kept, with no settings picture. CHECK_DIR is gone in both runs.
  - The pictures were deleted after the runs.
- Normal run again on the final code: passes, no settings picture, CHECK_DIR gone.

## Known limits

- The channel list changing a lot while settings are open (a new DM moving up) ends the check needlessly.
- An animation without ImageMagick ends the check needlessly.
- A hard kill (SIGKILL) runs no cleanup.

## Not verified

1. A live Ctrl+C while settings are open. It was tested offline only, with an exit at that place.
2. The whole panels area live. Only its settings steps were run, as the area opens unread channels and marks them read.
