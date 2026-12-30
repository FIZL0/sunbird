# B200: gg puts the message cursor on the oldest message, not a few below it

## Result

Fixed on Linux, in plugins/vimcord/src/cursor.rs and cursor_steps.rs (end_row, with a host test). The check is a new area, mc_ends, in scripts/microcord/wheel.sh. mc_ends fails on main and passes with the fix.

After, with the same command and load as before the fix: mc_ends PASS 3 times of 3, 0 of 30 gg and 0 of 30 G missed. Between the first and second run only comments and an unused variable changed. mc_wheel (B194 to B199) PASS on the final code, with gg pressed once at the top. vimcord's host tests: 237 pass.

## Before the fix

main's plugin code plus the new check, Linux, Microcord guest: #tall, G, wheel up 12, #long, #tall, gg, j, 10 times, then the same with G and k.

- `MICROCORD_HOLD_LOOPS=4 taskset -c 0,1 scripts/dev-linux/check-microcord.sh mc_ends` FAILS on main: "FAIL: gg, try 1: the key after it is 26 messages up, not 28". 1 of 10 gg missed, 0 of 10 G.
- Without busy loops the first 8 gg were right. Then the machine stalled (Discord's main thread for 40 s) and the run ended with a FAIL that is not this bug.

## Cause

Not the one the task guessed. In the failing try the list itself stood still with Tall 3 at the top, 2 s after gg. With only the task's idea built (look again until no other rows come), a debug run still failed, 27 up: no other rows came in 400 ms, and the list rested on a cut off Tall 2. So one scroll to the end can stop a few rows short. In the failing runs it was the first gg after Discord started. Likely the heights of rows never drawn are only estimated then; that is an inference, not looked up in Discord.

The task's cause is real too: in #long with 50 ms of lag the list drew its new rows about 240 ms after gg, past the fixed 150 ms.

The Tall 1 on screen in B197's screenshot fits this as well, as a Ctrl-u had come after the gg there.

## Fix

After gg and G, each look scrolls a page further, twice at most, and looks on until no other rows come for 400 ms. The message cursor goes along, only toward the end. It ends when another key moved the message cursor or another channel opened. In INSERT it does not scroll.

A debug run (still scrolling the whole way again) shows it at work: the first look found Tall 3 at the top, the next Tall 1, and j was right.

## Why B101's check missed it

B101's check (cursor_walk's 'k held' lines) holds k and j and never presses gg from up in a channel and then asks which message it reached. B101 is about a held key's speed; this is another bug, in other code. B197's check at the channel's top pressed gg twice to get round it; it now presses it once.

## Tried and failed

- Only looking again, as above.
- Scrolling to the very end again instead of a page: in #long, with 50 ms of lag, gg then j was 50, 118 and 148 up in three presses, where main had 23 and 63. gg went on through the messages Discord loads at the top. With a page each it is 37, 77 and 125.

## Trade-offs

- In a long channel gg can go up to two pages into the older messages Discord just loaded. The plugin README says so.
- Where the first scroll stopped short, the message cursor visibly moves a second time.

## Not verified

- Windows and macOS: the same plugin code, not run there.
- A stall of over 400 ms between two draws can still end the wait early, as for the scroll keys.
- G stopping short was never seen, before or after; it shares the code.
- Another key or a channel change ending the wait: read in code, not pressed on the real client.
- rustfmt and shellcheck: not installed here; formatted by hand.
