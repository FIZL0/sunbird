# T168: the click-open waits for the server and the cursor's bar

## Result

The check no longer fails from a wait that is too short. It still fails under load, and the cause is a real vimcord bug: a click on a server icon and at once `G k k k` can leave no message cursor. That is filed as B607.

## What changed

- mc_click_open (scripts/microcord/vimcord-steps.sh) used to sleep a fixed 1.5 s after the click. It now waits up to 10 s for the server's name in the window title, then up to 10 s for the message cursor's bar. It says how long after the click each came, requires the bar to still be there 1.5 s after it was first seen, and with no bar prints what vimcord logged since the click.
- mc_open (opens a place by its discord:// link) now waits 10 s after the link command ended, instead of 10 s from its start. The command is stopped after 60 s (was 20 s). It says how long the title took.

## Runs

With 12 busy loops on cores 0,1: `MICROCORD_LAG_MS=50 taskset -c 0,1`, load.sh t168 12 5, five runs of four clicks each.

- 3 of 5 runs failed, each on one click, all with "no cursor bar". Run 2 click 1: the server opened at most 4183 ms after the click, and no bar came by 14230 ms. Run 4 click 1: the server at 570 ms, no bar by 10747 ms. Run 5 click 2: the server at 805 ms, no bar by 11098 ms.
- The server opened on all 20 clicks, at 266 to 805 ms, once 4183 ms. These times were counted from the end of the click command and include sending the keys, so the 4183 ms does not prove that the old 1.5 s wait, which started after the keys, was too short there. The check now prints both the time since the click began and the time into the wait (added after these runs, on the spec review).
- On the 17 passing clicks the bar came 481 to 1340 ms after the click. The bar never came in the failed clicks.
- In the three failures vimcord logged nothing since the click (no "message cursor: k on" line). The screenshots show the right channel fully drawn, in NORMAL, messages pane, with no bar. So the four keys had no effect.

Without load (load.sh t168 0 1): passed. The server opened at 197 to 206 ms and the bar came at 214 to 240 ms.

Outputs are in ~/.cache/sunbird/microcord-check.t168-12-1 to t168-12-5 and t168-0-1 (run.txt, discord.log, shots/).

## More load

load.sh t168 30 2 (30 busy loops, two runs), after a change to the messages only: both runs failed, on 2 of 4 clicks each, again with no cursor bar more than 11 s after the click and "log: nothing".

- The server opened on all 8 clicks, at 414 to 1171 ms. On the 4 passing clicks the bar came 1338 to 2077 ms after the click.
- Links took 6.9 to 23.4 s to open, 8 of 10 of them over 10 s, and all opened. With mc_open's old wait of 10 s from the start those would have counted as not opened.

## Final code

- load.sh t168-final 0 1 (no load): passed. The server and the bar were there 5 to 24 ms into their waits.
- load.sh t168-final 12 1: failed on click 3 with no cursor bar (B607). The server opened 55 to 141 ms into the wait on all 4 clicks, and the other bars came 63 to 419 ms into theirs.
- mc_react and mc_dm_send, no load: passed. mc_react opens a place that is open already, which mc_open still gives up on after 10 s.

## Not verified

- Whether the lost keys reach vimcord. Not traced: it is not known if they went to Discord or were lost while the channel opened, or whether vimcord took them and dropped them.
- shellcheck (not installed); only `sh -n` was run.
- mc_open's callers in wheel.sh, voice.sh, touchpad.sh and keyboards.sh were not run (same function).

## Left behind

~/.cache/sunbird/microcord-check.t168-* (disposable accounts only).
