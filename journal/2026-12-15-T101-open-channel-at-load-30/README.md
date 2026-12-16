# T101: open a channel 5 times at load about 30

## What I did

- This was T61's check, left by hand while Discord was signed out. T96 saw it fail at load 90, where it left the window title as it was.
- No Phoenix was running at the start, so nothing had to be closed. Discord was signed in. Load (1 min) was about 2.5 at the start.
- Raised the load with a scratchpad script of 26 busy loops (`timeout 2400 sh -c 'while :; do :; done'`), on top of the other slots. A logger wrote /proc/loadavg every 10 s. I stopped the loops by pid afterwards.
- Killing the script's parent sh left its timeout children running. I stopped those by their pids too.
- Ran `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check` 5 times, one after another. Discord was signed in.
- The 1-minute load stayed between 25.2 and 33.3 over the 5 runs (13:45 to 14:03). The check's own hold lines read load 28.0 to 32.2.
- Every run: "open a channel (Ctrl+K Return)" went to "title changed" on the first try, so no retry (Escape and Ctrl+K Return once more) was needed.
- Every run ended "vimcord-check passed: no panic, every key had its effect". The whole list_hold area passed, all 5 times.
- Deleted each run's screenshots after it (they show private chats).
- No bug filed: nothing failed.

## Tried and failed

- None.

## Not verified

- The step at load 90, where T96 saw it fail, was not rerun here. The task asked only for about 30.
- Five runs cannot rule out a rare failure at load 30.
