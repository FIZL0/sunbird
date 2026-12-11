# T35 reaction picker live check: + opens Phoenix's picker on the message, screenshot looked at

T35 runs the F38a check that was skipped: the Linux check script opens Phoenix's own reaction picker on
a message and takes a screenshot of it. It passed on Linux Discord Phoenix 2.0.100825, and nothing in the
code changed.

## What I did

- Ran `VIMCORD_CHECK_AREAS=react VIMCORD_CHECK_SHOTS=<scratchpad>/shots sh scripts/dev-linux.sh vimcord-check`
  in vimcord-check's headless sway. The steps are in scripts/dev-linux/check-react.sh, added by F38a1b.
- Result: `vimcord-check passed: no panic, every key had its effect`. Each step had its effect:
  - G then k put the cursor on a message.
  - `+` changed the status bar to INSERT, the log said `reaction picker: opened on message` (once), and
    the screen changed.
  - t h u changed the screen.
  - Escape changed the status bar to NORMAL.
  - l changed the screen.
  - i changed the status bar.
  - Escape changed the status bar.
  - A second Escape closed the picker.
- Looked at the screenshot taken after `+`. Phoenix's own picker was open over the chat, near the
  message under the cursor. Its "Find the perfect reaction" search box was focused, and the status bar
  read `-- INSERT --`. The last screenshot showed the picker closed, NORMAL, and no reaction added to the
  message.
- Deleted the screenshots afterwards, because they show private chats.

## What I tried that failed

- The first run waited about 10 minutes for another slot's vimcord-check to free the lock. Then it
  stopped with "Discord Phoenix is running; close it first". That was the other check's Discord, still
  closing. A moment later no `discord-phoenix` process was left, and the second run went ahead.

## Not verified

- Picking an emoji (Return in the picker, `VIMCORD_CHECK_REACT_ENTER=1`). It was not run, because it adds
  a reaction to a real message that others see.
- Windows and macOS. The picker's locators are Linux only, and T36 is blocked because neither binary is on
  this machine.
