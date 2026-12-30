# T162: a link that opened nothing, cause not found

## Result

Partial. The failure did not come back, so its cause is not found and nothing is fixed.

The evidence speaks against the task's guess of a fixed wait that is too short, so the 10 s wait was not lengthened.

File changed: scripts/microcord/vimcord-steps.sh (mc_open). When the window title stays the same after 10 s, mc_open now prints the link command's exit status (or that it still runs) and Discord's process state and wait channel. It also keeps the link command's log as NN-link-command.log beside the screenshots. The link command is a second Discord (with Sunbird loaded) that hands the link to the first.

## Runs before the change

All with `MICROCORD_LAG_MS=50 taskset -c 0,1`, and a temporary trace in mc_open (removed after):

- mc_click_open: 6 runs (4 with 12 busy loops, 2 with 24).
- mc_start: 20 runs (8 with 12, 4 with 24, 4 with 40, 4 with 60).
- #general opened by its link in 26 of 26.
- The title changed 0.5 to 1.7 s after the link was sent (polling every 0.5 s).
- The link command exited 0 after 0.1 to 1.8 s.
- Discord was fully loaded at 36 to 142 s. So the slower starts are covered, and they are slower than B204's (main init about 105 s).

## The one failed run

Only one kept failed run was found: ~/.cache/sunbird/microcord-check.rX3FcZ (2026-12-28 14:07, fully loaded at 56.6 s).

- Its first two screenshots, 12 s apart, are byte for byte the same Friends page. Both the #general link and the DM link after it did nothing.
- About 24 s passed from the first link to the first click on a server icon.
- After that click, every link opened at once under the same load.
- Its log has no error that explains it.

Inferred, not proved: a wait a few seconds longer would not have helped.

Two guesses remain:

1. The link command hung. Its output was thrown away then.
2. Discord got the link and did not wake until the click.

## Ruled out

The link command searching Discord's code again (slow) because results were not saved. Sunbird saves them before Discord's main init, and the failed run's log shows the save step. Traced link commands reused all 190 saved results.

## Change tried

The new message was tried by temporarily opening #general twice. It printed "exit 0; Discord: state S, waits in ep_poll" and kept the log.

After that, the exit and log files were given a number per link. mc_react, which opens #general while it is already open, then ran that version's message path: it printed the same line, kept 02-link-command.log and passed. So in mc_react the line is expected and no fault.

## Final check

The task's check on the final code, 12 loops, 3 runs: #general opened and mc_click_open passed in 3 of 3. Discord was fully loaded at 34 to 37 s, a lighter load than B204 had.

## Not verified

- The cause.
- A real failure with the new message.
- shellcheck: not run.

## Next

At the next failure, read the kept link command log and Discord's state. Exit 0 with Discord in ep_poll would point at Discord not waking. "Still running" would point at the link command (its own limit is 20 s, so its exit 124 comes after the message).

## Left behind

The runs' screenshots and logs, ~/.cache/sunbird/microcord-check.t162-* (disposable accounts only).
