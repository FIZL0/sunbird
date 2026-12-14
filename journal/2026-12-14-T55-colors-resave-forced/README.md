# T55: run the Colors re-save on purpose

Task: run the check B87 skipped. The goal is to see the look check's re-save
rescue a Colors first pick that did not draw. B87's failure (Tokyo Night
keeping system24's 20 20 20 background) never came back, so the re-save
branch never ran.

## What I did

1. Added a switch to `check_look_palettes` in `scripts/dev-linux/check-look.sh`.
   With `CHECK_LOOK_UNDRAWN_FIRST_PICK=1`, the first pick saves `"system24"`
   in place of `"tokyo-night"`. It prints
   `Colors "tokyo-night" held back on purpose: saving "system24" in its place`.
   The background then stays system24's 20 20 20 through the 1.5 s + 5 s
   wait, as in B87's failure. So the check must take the re-save branch, and
   only the re-save of Tokyo Night can draw 26 27 38. Without the variable
   nothing changes.
2. Ran `CHECK_LOOK_UNDRAWN_FIRST_PICK=1 VIMCORD_CHECK_AREAS='dm look' sh scripts/dev-linux.sh vimcord-check release`.
   It built and launched Discord Phoenix, but Discord Phoenix on this computer
   is logged out. The window showed the login page, with a "This build
   expires in 6 days" banner. The check failed before the look area:
   "open a channel (Ctrl+K Return)" left the window title as it was, and
   "no DM open after Space ` and 8 J". I deleted the run's screenshot folder.
3. 2026-12-14, after a person signed Discord Phoenix in on omarchy-desktop: ran
   the same command again (it first waited for another vimcord-check's lock).
   It passed (`vimcord-check passed: no panic, every key had its effect`,
   exit 0). The Colors step printed, in order:

   ```
   Colors "tokyo-night" held back on purpose: saving "system24" in its place
   Colors "tokyo-night" not drawn yet (20 20 20); saving it again
   messages background 26 27 38
   messages background 18 52 86
   ```

   So the re-save branch ran and drew Tokyo Night's 26 27 38 within its 6.5 s
   wait. The other picks (omarchy, off, system24) and the rest of the look area
   passed as before. The run's screenshots show the person's chats; I looked at
   the list and deleted the folder. There is no screenshot after the re-save:
   the check takes one only after the first save (`Colors "system24"`, shot
   08); the re-save is checked by the background color read, not a picture.

## Tried that failed

- The first live run above failed because Discord Phoenix was logged out then.
  `~/.claude/ACCESS.md` has no Discord login. A person signed it in afterwards.

## How to run it

Run the command above. A pass shows the `held back on purpose` line, then
`Colors "tokyo-night" not drawn yet (20 20 20); saving it again`, then
`messages background 26 27 38`.

## What a forced pass shows

The forced run saves the wrong value (system24), and B87 saved the right
value that then did not draw. So a pass shows that saving Tokyo Night again
draws it. It does not show a stuck redraw clearing once the right value is
already saved. Only B87's failure coming back would show that.

## Not verified

- That a stuck redraw clears when the right value is already saved (B87's
  real failure). The forced run saves the wrong value first; only B87's
  failure coming back would show the other case. See "What a forced pass
  shows".
- shellcheck on the changed script. shellcheck is not installed here.
  `sh -n` passed.
