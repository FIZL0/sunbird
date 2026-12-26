# B111: a held k waits for older messages

## Result

Partly fixed.

- The answer the person gave is built. Yes: a held k passes once it reaches the oldest message Discord has loaded. vimcord logs "message cursor: k waits at the oldest loaded message". check-cursor-walk.sh (new check_hold_top) judges the hold up to the move onto that message.
- Found and fixed on the way: while Discord loaded older messages, a held k kept scrolling the list into empty space. The cursor left the screen and skipped 20 to 26 messages.
- Not fixed: at 6 busy loops on 2 cores the hold still often moves under 60 messages, because drawing itself is starved.

## Continues

journal/2026-12-14-B111-held-k-loaded-top, which says why T57's check missed it.

## The new check

- `scripts/dev-linux/check-microcord.sh mc_hold` (in scripts/microcord/vimcord-steps.sh). A 2 s held k in #long, a seeded channel of 150 messages, on Microcord's disposable account. It is not in the default run.
- MICROCORD_HOLD_LOOPS=N starts N busy loops. `taskset -c 0,1` pins all of them to 2 cores.
- The check also asks Microcord how many messages up the cursor ended (scripts/microcord/vimcord.py). So skipped messages fail.
- MICROCORD_LAG_MS now delays only port 443 (Discord to Microcord). On all of loopback, as in B183's runs, it slowed the client itself.

## Cause

Traced with temporary log lines and a relay that wrote only the paths of message requests. Both were removed.

- Discord 2.0.101321 opens a channel with the newest 10 messages (limit=10). It asks for 20 more (limit=20) only when the list shows the empty space above them.
- So a held k reaches the oldest loaded message after 9 moves, about 425 ms in.
- With 150 ms lag the load took about 535 ms, with no row drawn.
- vimcord took each scroll for one that had not brought a row yet, and scrolled half a page more, about every 41 ms.

## Before the fix

MICROCORD_LAG_MS=150, 3 runs: FAIL.

- Moved 23, 25 and 26 messages, but ended 49, 49 and 46 up ("it skipped some").
- No cursor bar on screen after the hold, in all 3.
- Longest gap 615 to 714 ms.

## The fix

- A wait on the edge row puts the cursor's row in the middle of the screen (align-message) instead of scrolling on. It does this at once for a held key, and after one nudge for a single press (cursor_steps.rs holds_in_middle, cursor.rs hold_row).
- With under 3 rows on screen after that, the row is taller than the screen, and the nudges go on as before (B126b).

## After the fix

MICROCORD_LAG_MS=150, 5 runs: 4 passed.

- 1 failed only on "no cursor bar 1.2 s into the hold". That was one screenshot; the bar was there after.
- Moved 40 to 47 messages.
- The skip check came in for the last of these runs: 46 moved, 46 up.

## No lag, no loops

- 3 runs of the final code: 2 passed (123 and 126 messages, 70 and 71 of 72 repeats, none skipped). 1 failed at a machine load of 17 (50 messages, gap 475 ms, none skipped).
- An earlier build of the fix passed at a machine load of 50: 125 messages, 70 of 72 repeats.

## Busy loops

- 4 busy loops on 2 cores (load 16 to 34), 2 runs: 99 and 87 messages (over 60), none skipped. But 58 and 53 of 72 repeats moved it (under 9 in 10), so it is still FAIL.
- 6 busy loops on 2 cores. Before: 4 runs, 46, 46, 23 and 8 messages. After: 3 runs, 50, 24 and 54. 2 of the after runs skipped 6 messages, and one k went to a newer message once.
- The 6-loop after runs came from a build before the centring step. Starved key repeats come so far apart that vimcord takes the key as let go (hold_speed). So a missing cursor row takes the nearest row either way.

## Tried and failed

- A guard that only 45 moves or more count as reaching the oldest loaded message (from the old journal's 50 at a time). Discord now loads 10 first, so the count is 9.
- Centring only with 3 rows or more on screen. A later wait began with 1 or 2 rows and scrolled away.
- Scrolling when the row's place was not known yet. Same result.

## Limit of the check

A list frozen for about 250 ms with the cursor on the edge row, after 9 moves or more, looks the same as waiting for older messages. The check judges it only up to there.

## Tests

- 2 new host tests in cursor_steps_tests.rs.
- 5 new cases in check-cursor-walk-repeats-test.sh.

## Not verified

- The person's own account (cursor_walk). Discord cannot sign in on this machine until they log out and back in (T142).
- A quiet machine. Load was 10 to 90 from other work all session.
- A load of about 52 held on purpose. Only the one run at 50 above.
