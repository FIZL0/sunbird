# B189: a held k on a busy machine skips messages and goes slowly

## Result

Partly fixed.

- In the last code, a held k no longer skipped messages or went the wrong way in the runs under "After".
- Not fixed: the pace. A held k still mostly moves under 60 messages in 2 s at 6 loops, and is not shown to be faster than before. Follow-up B189a.

## Why B101's check missed it

- B101's check ran cursor_walk at 4 busy loops, the load T57 saw.
- Its journal lists 6 loops as not reaching 60, and "Not verified".
- That check counts only the cursor's moves. It had no way to know a message was skipped.
- mc_hold (B111) compares with the server's own list.

## Before the fix

The code on main, with the check failing.

Command: `MICROCORD_HOLD_LOOPS=6 taskset -c 0,1 scripts/dev-linux/check-microcord.sh mc_hold`

- 54 messages. `FAIL: k held: the cursor moved 54 messages in 2 s (fewer than 60)`. It stood still for 499 ms.
- Three more runs, with only temporary log lines added: 43 messages; 19 messages with `FAIL: the cursor moved 19 messages but is 20 up: it skipped some`; and 55 messages, but 56 up.
- "One way only" was not reproduced. Its cause was read from the code: a key repeat over 250 ms late was taken as a first press. The wait for a first press takes the nearest row either way.

## Causes

Found with temporary timed log lines, since removed.

1. hold_speed.rs guessed from the time between presses whether a key was held. Gaps of up to 371 ms were seen. The key then started over at one message a press. The host already tells a key repeat from a press.
2. A nudge can take the cursor's row off screen. After 3 looks, the cursor took the next row drawn, skipping what lay between.
3. When the row was off screen on the side the key goes to, nothing scrolled to it. The cursor stood still until the key was let go.
4. look_back took 120 ms with no key repeat for a key let go. It scrolled back in the middle of a hold.
5. Discord gets no processor time for 200 to 700 ms at a stretch. The 250 and 300 ms limits on scrolls ran out in that time, so scrolls not yet drawn added up.
6. A waiting cursor whose row's place is not known sent two half-page scrolls 48 ms apart.

## The fix

- Hold::press takes whether the press is a key repeat. press.rs passes it on.
- A late key repeat counts for the repeats that never came. One per 40 ms, 4 at most.
- A tap never does this. This is why B101a had to revert the idea.
- A wait whose row is off screen scrolls to it (Landing::Back). It does this once per frame drawn, for up to 12 looks, and never goes to the nearest row before that.
- LET_GO_MS is 400.
- New file held_clock.rs. Scroll limits count only the time Discord ran.
- The second scroll of a waiting held key goes through the same limit (held_back).
- Side effect: quick taps never speed up now.

## Tried and failed

- Scrolling back on every look. The scrolls added up and took the list past the cursor the other way. One run skipped 16.
- A nudge of 0.8 page for a late key repeat. In 3 of about 19 runs the cursor bar was missing after the hold. Back to half a page.
- Comparing runs without watching the machine's load. The load went from 9 to 73 from other work, and the results moved with it.

## After

Pairs in turn, 6 loops. Each run started at a load under 12. The first old run was at 29.

This was the code before the review fixes.

- New code, k: 73, 67, 72, 41 and 73 messages. None skipped, none the wrong way.
- New code, j: 68, 50 (went 51, so it skipped 1), 60 and 72.
- Main, k: one run cut off at 290 s, then 68, 26, 82 and 33. One of them ended 42 up, having skipped 9, and lost the bar.
- Main, j: 86 and 56.
- One new run had no bar 1.2 s into the hold.
- All runs, old and new, still fail "fewer than 9 in 10" key repeats, as Discord never gets them.

Final code, against the same code with each late repeat catching up by its own gap, 5 pairs in turn, 6 loops, each started at a load of 9 to 12:

- Final code, k: 33, 28, 42, 57 and 71 messages, none skipped, none the wrong way. One run had no bar 1.2 s into the hold. Its one held j: 44.
- By each gap, k: 55, 50, 49, 39 and 50, none skipped. One run had no bar after the hold; one was taken for waiting 39 up, where Discord had more loaded.
- The two are about equal. An earlier 5 runs by each gap gave 9, 29, 28, 30 and 36 while the load came down from about 40, and looked like the rule's fault; the pairs did not show that.

So the check's three lines: no skip and no wrong way in 25 k runs in a row since the list scrolls back once per frame (5 of them at a load of up to 73), where the old code skipped in 3 of 8. 'fewer than 60' still fails in 4 of the final code's 5 runs. The pace is not shown to be better than main's: 41 to 73 in one set of pairs, 28 to 71 in the next. Follow-up filed.

mc_click_open again, 3 runs each in turn: final code's logic 3 of 3 PASS (by each gap), main 3 of 3 PASS.

Other checks, same code:

- Lag 150 ms: mc_tall 2 of 2 PASS. mc_hold 2 of 2 PASS.
- No loops: k 118 and 105, none skipped. j 107 and 89. Once, j moved 6 after the key was let go, after a 255 ms stall.
- mc_click_open: 1 of 2 PASS. One of 8 clicks had no cursor bar.

## Review fixes

- A j during a k's wait takes back the whole late key repeat.
- The review also asked that each late key repeat catch up by its own gap. Tried and taken back, see Final code.
- The repeat delay is not counted as a stall.
- INSERT scrolls nothing.

## Tests

- 224 vimcord host tests pass.
- New held_clock_tests.rs.
- hold_speed_tests.rs rewritten.
- New cases in cursor_steps_tests.rs.

## Not verified

- The person's own account. Discord cannot sign in on this machine (T142).
- The "one way only" FAIL live. It was not reproduced here.
- The j that skipped 1. Its cause was not found.

- The final code with no loops, with lag 150 ms, and in mc_tall. Those ran on the code just before the review fixes.
- Why the cursor bar is sometimes gone after a hold though the host reports its row on screen. Main shows it too.
