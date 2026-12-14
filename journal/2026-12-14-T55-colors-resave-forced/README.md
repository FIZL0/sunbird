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

## Tried that failed

- The live run above (logged out). `~/.claude/ACCESS.md` has no Discord
  login. B93, B94 and T41 are blocked on the same login.

## How to run it once logged in

Run the command above. A pass shows the `held back on purpose` line, then
`Colors "tokyo-night" not drawn yet (20 20 20); saving it again`, then
`messages background 26 27 38`.

## What a forced pass shows

The forced run saves the wrong value (system24), and B87 saved the right
value that then did not draw. So a pass shows that saving Tokyo Night again
draws it. It does not show a stuck redraw clearing once the right value is
already saved. Only B87's failure coming back would show that.

## Not verified

- That the re-save draws Tokyo Night. The live check needs a logged-in
  Discord Phoenix on this computer, and it is logged out. Only a person can
  log in (QR code or password).
- shellcheck on the changed script. shellcheck is not installed here.
  `sh -n` passed.
