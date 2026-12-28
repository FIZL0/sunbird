# T158: wheel and drawn-messages rows on Windows

Result: partly passes. The bug B193 fixed is gone on Windows: after a wheel drawn-messages answers 10 to 12 rows, never 1 or 2, and a channel with one message answers 1. Two of the task's checks do not hold every time:

- The count is the number of messages on the screenshot in 4 of 16 wheels; it is one or two too many in the others.
- When the wheel took the message cursor off screen, k put it on a row hidden behind the message box in 10 of 13 wheels, the 8 notches of the task among them. With the cursor still on screen (3 wheels, the task's 1 and 3 notches among them) k was right.

Filed as B194. No code changed.

## Results: #long (150 messages), pane 3

| Wheel | First answer after the wheel | Messages seen on the screenshot before k | Where k put the cursor |
|---|---|---|---|
| up 1 | 11 (140..150) | 10 (140..149) | 141, on screen (cursor was on 142) |
| up 3 | 10 (137..146) | 10 (137..146) | 141, on screen (cursor was on 142) |
| up 8 | 12 (129..140), then 11 (129..139) once redrawn | 10 (129..138) | 139, not visible (cursor was off screen, on 142) |

Then 13 more wheels (up 1, 2, 3, 5, 8, down 1), compared by a script that finds avatars and the cursor's bar in the shots. They follow one another without a new G k k, except that each up 8 starts from the newest message with one k, so the cursor was mostly off screen: the 10 of 16 below is not the rate for the task's own steps.

| Wheel, in order | First answer | Avatars seen | k put the cursor on | Bar |
|---|---|---|---|---|
| up 1 | 11 (123..133) | 10 | 133 | none |
| up 3 | 10 (119..128) | 9 | 128 | 2 px |
| up 8 | 11 (129..139) | 10 | 139 | none |
| up 1 | 10 (128..137) | 10 | 137 | 17 px |
| up 1 | 11 (126..136) | 10 | 136 | none |
| up 2 | 11 (123..133) | 10 | 133 | none |
| up 8 | 11 (129..139) | 10 | 139 | none |
| up 3 | 10 (125..134) | 10 | 134 | 12 px |
| up 1 | 11 (123..133) | 10 | 133 | none |
| up 5 | 11 (115..125) | 10 | 125 | none |
| up 8 | 12 (129..140), then 11 | 10 | 139 | none |
| up 8 | 12 (129..140), then 11 | 10 | 139 | none |
| down 1 | 10 (131..140) | 10 | 138 | whole |

All 16 wheels:

| First answer compared with the avatars seen | Wheels |
|---|---|
| Equal | 4 |
| One more | 9 |
| Two more (all up 8, 3 of its 5 tries) | 3 |

After k, all 16 wheels:

| Result | Times |
|---|---|
| Bar visible, cursor still on screen after the wheel (k moved one message up, as it should) | 3 |
| Bar visible, only 2 to 17 px of the last row above the message box | 3 |
| No bar: the wheel had taken the cursor off screen, so k goes on the last row answered | 10 |

The next k goes to the row above, which is visible.

Why one more (inferred from pixel positions, not traced): the list reaches a little below the message box's top edge, so a last row whose top margin alone is inside the list is counted.

One message (a DM, opened from #long after a wheel there; shot dm-4k.png): 1 row, and k puts the message cursor on it. After a wheel of 3 there is still 1 row and the cursor stays.

Shots in shots/: w1-1wheel.png, w1-2k.png, w3-1wheel.png, w3-2k.png, w8-1wheel.png, w8-2k.png (no bar), dm-4k.png.

## How it was run

- VM: windows-vm, Server 2025, 1280x800.
- Discord Phoenix 2.0.101652 windows-x86_64, the pin. SHA-256 checked.
- Loader and injector cross-built from bba40250 (dev-fast, x86_64-pc-windows-gnu).
- Microcord on loopback with a TLS proxy, reached with `ssh -R 443`. Disposable account from scripts/microcord/fixture.py and vimcord.py.
- Hosts, CA and credentials as T155.
- Input was real SendInput (keys, wheel) with the pointer left in the list. 3 s from wheel to screenshot, then k.

## Differences from the task

- vimcord holds no keys on Windows since B186. A scratch build of vimcord (not committed) took each plain key with Alt, and logged each drawn-messages answer and each cursor move. To make it again: in press.rs, `alt: true` in every Shortcut it holds and tries (`alt: !key.ctrl()` in `hold`), and in cursor.rs a log line after `drawn_messages()` in `rows` and at the start of `put`. The shipped vimcord cannot reach this on Windows.
- G does nothing there. The host cannot scroll the list and refuses Page Down (log: "cannot send PageDown: invalid"), so the wheel went down 60 notches to the newest message instead, then k.

## Tried and failed

- Opening #long by its discord:// link started a second Sunbird that asked to install Discord. Cancelled; channels were opened by clicks.
- The VM was force-stopped three times mid-run (docker stop with 5 s). Cause: the windows-vm container was created from a lumen runner slot, so it carries the labels agent-runner.run=<lumen's run> and agent-runner.slot=1, and agent-runner stops it each time lumen's slot 1 ends a session (each stop came 6 s after such an end in lumen's run log). Nobody was using it. The VM was started again and the up cases rerun; the longer down wheels were not. Worth knowing for the next Windows check. The fix is recreating the container without those labels, or in agent-runner; not done here.

## Cleanup

The VM was stopped before and is stopped now (clean shutdown). Removed and checked: scheduled tasks, this check's 4 credentials, the CA, hosts lines, C:\t158, Discord's and Sunbird's folders, registry values. Left as found: 2 credentials of an earlier disposable Microcord account that were already there. Microcord is stopped.

## Not verified

- Linux, and whether k lands on a hidden row there too (B194).
- Wheels down other than 1 notch (the VM was stopped mid-run).
- A real mouse or touchpad.
- Discord 2.0.101989.
- Windows arm64.
- What the shipped vimcord would do, as its keys are off on Windows.
