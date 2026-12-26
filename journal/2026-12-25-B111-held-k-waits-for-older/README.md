# B111: a held k waits for older messages

## Result

Partly fixed.

- The hold is judged up to the oldest message Discord has loaded. This was the DECIDE's Yes; the runner took it after 48 h unanswered, and no person answered. vimcord logs "message cursor: k waits at the oldest loaded message", and check-cursor-walk.sh (new check_hold_top) judges the hold up to the move onto that message.
- Fixed: while Discord loads older messages, a held k scrolled on into empty space. It lost the cursor bar and skipped messages.
- Not fixed: at 6 busy loops on 2 cores, a held k still moves under 60 messages in 2 s, and 4 loops still fail the pace. Follow-up B189.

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

The code before B111, with the check failing.

MICROCORD_LAG_MS=150, 3 runs, all FAIL.

- Moved 23, 25 and 26 messages, but ended 49, 49 and 46 up ("it skipped some").
- No cursor bar on screen after the hold in 2 of the 3.
- Longest gap 615 to 714 ms.

6 loops, 4 runs, all FAIL: 46, 46, 23 and 8 messages.

## The fix

- A wait on the edge row holds the row once. A k puts the row at the top of the screen, and a j at the bottom (align_message in cursor.rs hold_row). Then the list scrolls half a page (MOST_NUDGE_PAGES), whatever the row's height.
- A held key does this at once. A single press first takes one nudge (cursor_steps.rs at_edge_does).
- It is not done again for HELD_MS (1500 ms) while the cursor waits. Another direction or another move forgets it.
- A held key's nudge that brought no new edge row is not followed by another for EDGE_MS (300 ms) (cursor.rs nudge_list).
- Why once: Discord draws nothing while it loads, so the host still gives the row's old place, and repeats add up.

## After the fix

Final code, commit "a held key retries a lost scroll after 300 ms". Each run had a machine load of 8 to 38 from other work.

MICROCORD_LAG_MS=150, 4 runs:

- mc_hold 4 of 4 PASS: 35, 35, 42 and 38 messages, none skipped.
- mc_tall 4 of 4 PASS.

No lag, no loops, 2 runs:

- k: 115 and 119 messages, 71 of 72 repeats both times, none skipped.
- 1 PASS, 1 FAIL on the held j only: 49 messages, and the cursor stood still for 593 ms. The cause was not found. Seen once.

4 loops, alternating with the code before B111, 3 pairs. All 6 FAIL on pace.

- Before: k moved 108, 67 and 66 messages. One skipped 5, and its j skipped 26.
- After: 82, 63 and 81 messages, none skipped.
- So the pace is about the same, with fewer skips. 3 pairs are few.

6 loops, 3 runs, all FAIL: 28, 58 and 38 messages, one skipped 2. No better than before.

mc_click_open (B183) with lag 50: 2 of 2 PASS.

213 vimcord host tests pass, and the 3 check-cursor-walk*-test.sh.

## Tried and failed

- A row in the middle of the screen. It got stuck 15 up on a message taller than the screen, and the check passed wrongly. That led to mc_tall, and to the rule in mc_hold that a stop must be at 9, 29, 49... messages up (Discord loads 10, then 20 at a time).
- Holding the row on every look, or every other look. The repeats added up. At lag 150, 0 of 3 runs passed, with up to 27 skipped.
- Holding once but still nudging. 4 runs; 3 skipped 7 to 10 messages at the second wait.
- A nudge limit of 1500 ms. The lag was fine, but a scroll lost under load was not retried. 4 loops gave 73, 16, 27 and 60 messages, against 39, 61, 64 and 56 before B111, with pauses of 725 and 792 ms. So 300 ms. In that version mc_tall also failed once in 7 runs: single presses moved 14 but ended 17 up. The cause was not found, and it was not seen in the 4 final runs.
- A guard that only 45 moves or more count as reaching the oldest loaded message. Discord now loads 10 first, so the count is 9.
- Scrolling when the row's place was not known yet. Same result.

## Spec review

Fixed:

- A held row was remembered after a key of the other direction.
- A wait that gave up scrolled a held row again.

Left on purpose:

- After 1.5 s of loading, the row can be held a second time from an old place.
- An unmeasured row waits, then is nudged when the wait gives up.
- A list frozen after 9 or more moves looks like waiting. Only mc_hold checks the 9/29/49 rule; cursor_walk does not.

Allowance: one lost repeat is allowed in a short stretch before the oldest loaded message, as 8 of 9 is under 9 in 10.

## Limit of the check

A list frozen for about 250 ms with the cursor on the edge row, after 9 moves or more, looks the same as waiting for older messages. The check judges it only up to there.

## Tests

- 2 new host tests in cursor_steps_tests.rs.
- 7 new cases in check-cursor-walk-repeats-test.sh.

## Not verified

- The person's own account (cursor_walk). Discord cannot sign in on this machine until they log out and back in (T142).
- A deliberately held machine load of about 52. It would slow other agents. No-lag runs of earlier builds happened at loads of 45 to 91, with mixed results.
- 4 loops on a quiet machine. The lowest load at a start was about 7.
- Real slow networks. Only the simulated delay was tested.
