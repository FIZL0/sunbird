# B94: a held j or k speeds up

## Question

A held j or k in the messages pane moved one message per key repeat, so it felt slow. Can it move faster, and does the fix hold when checked live?

## Result

Fixed and checked live on 2026-12-14 afternoon on omarchy-desktop, before and after. Before, the check failed on main's code: a held k moved 58 messages in 2 s. After, the check passed in run 5: a held k moved 90 messages in 2 s and a held j moved 88.

## Why B72's check missed it

- B72's check measured moves against repeats. It passed at 3 moves in 4 repeats. That proves no message is skipped and nothing queues. It never set a floor on how far the cursor goes in 2 s.
- B72 lowered that bar after runs moved 49 and 53 of about 71 repeats. So the speed the person calls slow passed. That speed is 49 to 62 messages in 2 s in the check's channel. Repeats are dropped at the list's edge while it draws.
- One message per repeat is also the most a held key can move. No change to the waits could make it feel faster than the repeat rate.

## What changed

- plugins/vimcord/src/hold_speed.rs (new): presses of the same key at most 80 ms apart are one held key. The first 10 presses move 1 message each. Presses 11 to 20 move 2. Later ones move 3. Taps by hand (100 ms or more apart) always move 1. The 250 ms repeat delay starts a new run, so the first 10 count from the first repeat.
- plugins/vimcord/src/hold_speed_tests.rs (new): host tests for hold_speed, 7 tests.
- plugins/vimcord/src/cursor.rs: `along` asks hold_speed for the speed. A move goes that many rows on, as far as the rows on screen reach. It nudges the list once the row comes within the margin of the edge. A wait at the edge takes that many rows, clamped to the speed, so nothing queues. A nudge scrolls speed times as far, up to half a page. A wait of several rows that lands partway at the edge ends there and nudges the list. Nothing moves after the key is let go. When a move skips messages, the log says "message cursor: k on <id> by 3".
- At speed 1 every path is the same as before. The 148 host tests pass, B66, B69 and B72's cursor_steps tests included.
- scripts/dev-linux/check-cursor-walk.sh: the hold check sums messages from the "by N" lines. It needs at least 60 for a 2 s hold of k (`CHECK_HOLD_LEAST`). A short channel needs fewer, and j needs as many as k moved, up to 60. It looks for the cursor's blue bar (`check_cursor_bar` from check-scroll.sh) 1.2 s into the hold and after it. It does not ask a held j to visit k's messages, since both skip.
- The same script: the fast bursts and the holds moved into check_cursor_walk_bursts, so both walk paths run them. A new check_walk_one_above handles a channel with only one message above the newest. There, one j must go to a newer message. Before this, the slow walk expected j to land on the oldest message and miscounted by one.
- The spec review found that the message sum read the wrong field. Fixed. Tested on a made-up log: 1 + 3 + 2 = 6.

## This session

Every run used LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix, because vimcord-check otherwise opens a signed-out Discord (T74). The command was `LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix VIMCORD_CHECK_AREAS=cursor_walk sh scripts/dev-linux.sh vimcord-check`.

- Before (the bug on main's code, without the fix): a scratch worktree of main (b97bf5a0). plugins/vimcord/src/cursor.rs, lib.rs and host-tests/src/lib.rs were put back to 6be95dd9^, and hold_speed.rs and hold_speed_tests.rs were removed. It used main's check-cursor-walk.sh. Result: "held k 2009 ms: about 71 repeats, the cursor moved 58 messages in 58 moves" and "FAIL: k held: the cursor moved 58 messages in 2 s (fewer than 60)". Held j: 58 in 58 moves. One message per repeat. The slow walk and the 10-press bursts passed, one message per tap.
- Run 1, system load about 140: k held moved 0. Discord's main thread hung 6 s ("main thread stall ended len_ms=6145 hang=true"), and the long channel did not open. Tells nothing.
- Run 2: held k 94 messages in 46 moves, held j 92 in 45, 0 moves after release, no "no cursor bar" fail. It failed the slow walk: "j: the walk down did not visit the messages k visited". The first channel had only one message above the newest. The first k reached the oldest message, and every press of the slow walk stayed there. vimcord was right (k up one, then stayed; j down one). The check was wrong. Fixed with check_walk_one_above.
- Run 3, load about 150: the first k logged no move, so the check skipped the walk and passed. Not counted.
- Run 4, load about 160 at the start: the one-above path passed ("the channel's oldest message after the first k: the walk's presses stayed there", "1 j from the oldest message: one newer"). Held k 85 messages in 52 moves. Held j only 44 in 28 moves: FAIL (fewer than 60). The log shows why. Under load Discord stalls, so repeats come more than 80 ms apart. hold_speed counts that as a new press run, and the speed fell back to one message (single moves between "by 2" moves).
- Run 5, system load 54 to 238 during it: passed whole. "held k 2018 ms: about 71 repeats, the cursor moved 90 messages in 46 moves, 0 moves after release". "held j 2015 ms: ... 88 messages in 50 moves". One tap still one message. "vimcord-check passed: no panic, every key had its effect".
- Three starts were refused at once with "Discord Phoenix is running; close it first". Another slot's check freed its lock before its Discord quit. Filed T75. The refused starts are not counted.

## Not verified

- How the speed feels on the person's own Hyprland desktop. The check measures counts only, so this is taste.
- A held j under heavy load (system load over about 150) can fall short of 60 in 2 s. Discord stalls past hold_speed's 80 ms gap, and the speed-up restarts (run 4). Not changed: the 80 ms bound keeps hand taps at one message. In runs 2 and 5 both j and k passed, at loads that still reached 100 to 240.

## Privacy

Screenshots were looked at and deleted, because they show private chats. None were committed.
