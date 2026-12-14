# T61: wait for the quick switcher before Return

Task: stop vimcord-check from sending Return too early. Its first step,
"open a channel (Ctrl+K Return)", sent Return 800 ms after Ctrl+K. In one of
T30's runs, at load about 30, the quick switcher was not open yet, so Return
did nothing and the step failed with "left the window title as it was".

## What I did

1. Changed `scripts/dev-linux/vimcord-check.sh` (only file changed):
   - New `check_wait_switcher`: after Ctrl+K, waits up to 5 s for the screen
     to change from the screenshot taken before Ctrl+K. Then it waits for one
     screenshot that stays the same, so the switcher is drawn whole.
   - New `check_open_channel`: Ctrl+K, wait, Return. If the window title
     stays the same, it sends Escape, waits 1 s, and tries once more. If the
     second try also leaves the title, the check fails as before.
   - The old fixed 800 ms step line is replaced by `check_open_channel`.
2. `sh -n` passes on the script. shellcheck is not installed here.
3. Ran `VIMCORD_CHECK_AREAS=" " scripts/dev-linux.sh vimcord-check` on
   2026-12-14 at load about 60 (other slots' builds). It built and launched
   Discord Phoenix, turned vimcord on, and ran the open-channel step. It
   said "title unchanged; Escape and Ctrl+K Return once more", tried again
   (so the second try runs) and failed with "left the window title as it was". I deleted the screenshots
   after looking at them; they showed a login QR code.

## Result

The run failed. The screenshot showed Discord's login page, so Discord
Phoenix is logged out on this computer (as T57 found). The check never got
to a channel list, so the new wait was not tested on a real switcher.

The login page's background moves, so the screen changes after Ctrl+K even
with no switcher open. The wait then ends at its 5 s limit or when two
screenshots match. On a logged-in Discord, the switcher opening is what
changes the screen.

## Review

- Fixed: when the first try's channel opened late (after `check_step`'s
  1.5 s), the second Ctrl+K Return could leave it and the step would fail
  though it worked. The title is read again 1 s later, before the second try.
- Kept: the wait takes any screen change then one still shot as "the
  switcher is open". Something else that moves on screen (a blinking cursor,
  a typing line) could end the wait early; the second try covers that case.
  A failed step still lets the areas run, as before T61.

## Not verified

- The task's check: the step passes in 5 runs in a row with the load held at
  about 30 by busy loops (`VIMCORD_CHECK_AREAS=list_hold`). Discord Phoenix
  is logged out here, and only a person can log in (QR code or password).
  `~/.claude/ACCESS.md` has no Discord login.
- That the wait sees the switcher open on a real channel list.
