# B159a: vimcord-check types a name only into an open quick switcher

vimcord-check's honeypot and big-server checks typed #name and Return once the screen had merely changed after Ctrl+K. With no quick switcher open, the name went into the message box and Return sent it. Audit R74a, S1. Fixed: the check now types the name only when it sees the quick switcher open, and stops otherwise. The big-server hold check still has an older fault, filed as B167.

## What I did

- New scripts/dev-linux/check-switcher-guard.sh: check_switcher_open_channel waits up to 5 s for check_switcher_open to say open in two looks on end, types #name, looks again 3 s later, then presses Return. Otherwise it says FAIL and exits the check, pressing no more keys. A name typed before the switcher closed may stay unsent in the message box, and the FAIL line says so.
- Both places that open a channel call check_switcher_open_channel. vimcord-check.sh sources the new file.
- check-honeypot-test.sh got a stand-in for check_switcher_open and sources the new file. This was needed to keep that test passing.
- New offline test scripts/dev-linux/check-switcher-guard-test.sh (run: `sh scripts/dev-linux/check-switcher-guard-test.sh`).

## Before (main)

The new test failed on main's code, run with an empty guard file:

- `FAIL check_honeypot_leave: the switcher never opens: sent 'text #general,key Return,'`. The same happened in check_big_server_hold_run, for an unreadable screen, and for a switcher that closes once the name is typed.
- `check-switcher-guard-test failed`.

## After (this branch)

- check-switcher-guard-test passed (10 cases).
- check-honeypot-test, check-long-first-test and check-shots-cleanup-test passed.
- Live run, after the fix only, in the headless sway. A throwaway probe step (not in the repo) called one channel a honeypot:
  - Leaving a channel, the check opened another one through the guard.
  - With no switcher open, the guard stopped with its FAIL line and typed nothing.
  - The guard also sees the switcher at Discord's 110% zoom.
  - In the big_server_hold area, the name was typed and Return pressed with the switcher open. That area then failed for an older reason: its pick takes a channel name found once in its server, but other servers have a channel of that name, so the switcher opened another server's channel. Filed as B167.
- Window heights: a live run at VIMCORD_CHECK_H=1000 first stopped at the guard, as check_switcher_open looked at a fixed row. Measured live at 700, 800, 900, 1000 and 1200 px, the switcher's top edge is always 186 px above the window's middle, and nothing matches with it closed. check_switcher_open (check-switcher.sh) now counts from the middle; at 800 px it looks at the same rows as before. The probe run at 1000 px then passed.
- Screenshots were deleted, and zoom and Colors were put back. The run installed this branch's vimcord build; its source is the same as main's.

## Not verified

- big_server_hold past the opening (the j and k holds) live, because of the pick above.
- A switcher that really fails to open on a real honeypot, on purpose, since that risks a ban.
- shellcheck is not installed on this machine, so the scripts were not linted.
