# T165: mc_wheel makes every look again after a Discord stall

## Result

Partial. All looks of mc_wheel (scripts/microcord/wheel.sh) are made again after a stall, but 3 passes in a row beside a loaded machine were not reached: 2 of 6 runs passed. The misses left are in tries with no stall: vimcord bug B505. T165a repeats the check after B505.

## Changed

- mc_steady runs a look from its own start, 3 times at most, and only the last try counts.
- The gg step at #tall's top is included, except with MICROCORD_HOLD_LOOPS, which stalls Discord on purpose.
- mc_stalled matches 'main thread stall' (logged 2 s after a stall starts), waits 2.5 s for it after a miss, then lets the stall end. A miss is measured again after 3 s.
- mc_wheel_open opens a link again when its command was killed by a signal. mc_ends uses it too.
- README updated.

## Load

- 12 busy loops on 2 processors: no stall logged; both link commands died, so the looks said nothing.
- 30 loops from the start: Discord itself died at start.
- 30 loops from the first step on: no stall, frames of about 0.3 to 0.7 s, real misses (B505).
- 100 loops on the main thread's processor for 6 s at a time: some stalls, slow frames too.
- Best: freeze.py in this folder. It stops only Discord's main thread for 5 s with ptrace every 60 to 90 s, with 4 busy loops, on 4 processors (CORES=). Up to 5 such runs side by side.

Run as: `CORES=0-3 python3 -I journal/2026-12-30-T165-wheel-looks-after-stall/freeze.py 4 <name> mc_wheel 75 5`

## Runs with freeze.py

| run | code | stalls | result |
| --- | --- | --- | --- |
| old4 | main's wheel.sh | 4 | FAIL '#tall did not open', link command killed by real-time signal 30. It never reached the later looks, and none of its looks missed. |
| new4 | first version | 11 | FAIL, Ctrl-f press 1 15 px in a third try with no stall. |
| new5 | same | | PASS |
| new6 | same | 6 | PASS |
| final | gg step repeated | 10 | FAIL, Ctrl-u press 6 0 px. |
| final2 | with the review's fixes | 8 | FAIL: Ctrl-u press 2, Ctrl-y first key in #tall, d press 1 (15 px), k after wheel down 3. The last three were 30 s or more from any stall. |
| final3 | same code | 8 | FAIL, Ctrl-u press 3, its only one. |
| no201 | B201's fix taken out | 12 | FAIL, j after wheel down 5 and 3, 13 px (also one L miss, 0 px). |
| no197 | B197's fix taken out | | FAIL, Ctrl-f and d press 1, 15 px (also the gg step, 'nowhere', then not yet repeated). |

With no load and no stalls (final code): mc_wheel PASS with 0 misses, and mc_ends PASS, 10 of 10 gg and 10 of 10 G.

So the check still fails without either fix. But new4 and final2 show the 15 px miss with B197's fix in, so that miss alone does not prove the fix is gone.

## Found beside it

The link command and Discord were killed by signal 64 (sunhook's thread stop). Noted on T167. B201's run 5 '#tall did not open' is likely the same.

## Not verified

- A pass of the final code beside a load.
- The cause of the misses without a stall.
- That main's older looks fail from a stall (old4 ended earlier).
- mc_touchpad with the changed shared functions.
- mc_wheel with MICROCORD_HOLD_LOOPS.
- shellcheck (not installed), only `sh -n`.

Left behind: ~/.cache/sunbird/microcord-check.t165-* (disposable accounts only).
