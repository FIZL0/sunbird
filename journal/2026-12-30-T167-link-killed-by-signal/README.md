# T167: the first link opens nothing because a signal kills the link command

## Result

Fixed in the check. The cause is found. mc_open (scripts/microcord/vimcord-steps.sh) opens the link again when a signal killed its command, for every area. The product side, Discord itself killed at its start, is filed as B528.

## Failed run

The three lines from T165's failed run: the link command exited 192, Discord's state was S (waiting in ep_poll), and the mouse move opened nothing. So the main Discord never got the link and was simply idle: not a wait that was too short, and not a Discord that needed waking.

## Cause

Proved with late.sh, which compiles sunhook's own common/sh_fixup.c (rev 728582a). sunhook sends SIGRTMAX to every thread per hook round. A thread late in one round keeps that signal queued. In the next round the old signal parks it, so parked equals sent and sh_fixup_resume restores the default action, while that round's own signal is still queued: it kills the process. This is simpler than T165's guess: no thread needs to be counted twice.

Results of 20 runs each:

- On time: 0 killed.
- Late: 20 killed, exit 192.
- Late, but with a no-op SIGRTMAX handler set before the first round: 0 killed.

The harness makes the thread late by blocking the signal, not by load.

Usage: `sh late.sh <sunhook checkout> <output folder>`.

## Real runs

With 12 busy loops on cores 0,1: `MICROCORD_LAG_MS=50 taskset -c 0,1`, mc_click_open.

- l1 failed: the main Discord exited at its start while putting hooks in (likely B528; no signal line was printed).
- l2 passed with no kill.
- l3: 8 kills, all links opened after 1 to 3 more tries, then click 4 did not open the server.
- l4: 3 kills, all links opened, then click 4 showed no cursor bar.

In both, click 4 failed after its link had opened. That is filed as T168.

Without load:

- mc_click_open passed with no kill.
- With a stand-in for Discord that kills itself with signal 64 on every link: 5 tries each time, then "the title is still ..." and FAIL for #general, as it should. That line said "after 10 s", which is wrong when the last try is killed early; it now names the try. 

The spec review then found that the first version's loop used `mc_try`, which mc_ends counts with: mc_ends would never have ended. Renamed, and the link is now opened again only after exit 192, so another crash of the link command still shows as a failure. Final code:

- mc_ends, no load: PASS, 10 tries of each.
- l5 (12 loops): PASS, 2 kills, both opened again.
- l6 (12 loops): #general opened on the 5th and last try, then click 1 showed no cursor bar (T168). So 5 tries can be too few until B528 is fixed.
- The stand-in again: 5 tries, then FAIL for #general.

mc_wheel_open keeps its own 5 tries around mc_open, so a link in wheel.sh can be opened up to 25 times when all are killed.

## Not verified

- That the real kills under load come by exactly this path (exit code, sender and timing fit; it was not traced in Discord itself).
- Why l1's Discord exited.
- mc_open's callers in voice.sh, touchpad.sh and keyboards.sh with a killed command (same function, not run).
- shellcheck (not installed); only `sh -n` was run.

## Left behind

~/.cache/sunbird/microcord-check.t167-* (disposable accounts only).
