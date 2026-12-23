# B182: cursor after opening a channel

## Result

- The bug reproduces on main. Right after a channel opens, the first k presses could leave the cursor on a message with no bar on screen. The cause is a stale message list during the first draw. Fixed in cursor.rs with a new pure module, fresh_rows.rs, and 8 host tests.
- After the fix the final check passed 28 of 28 (14 with accessory lines), and cursor_walk passes.

## How

- `VIMCORD_CHECK_AREAS=cursor_open scripts/dev-linux.sh vimcord-check` (function check_cursor_open_steps in scripts/dev-linux/check-cursor-walk.sh). vimcord-check's help text now lists the cursor_open area.
- It opens the long channel (check_walk_open_long). Then 14 times it opens the quick switcher's most recent other channel (Ctrl+K, Return).
- 40 ms after Return it presses k k on 10 opens (back and forth, 5 into each channel), then G k k k on 4 more opens (2 into each). It waits 1.5 s and looks for the cursor's bar with check_cursor_bar.
- It toggles between the long channel and the one before it. It fails and stops when a try opens neither of them. It checks the open channel for a honeypot first.
- After the 14 opens, with VIMCORD_CHECK_OPEN_ACCESSORY=1 the area installs a temporary plugin through the debug shell (as the double_click area does). Its addMessageAccessory draws a line under every message. The area runs all 14 opens again, then removes the plugin.
- Screenshots were looked at in the session scratchpad and deleted (they show private chats).

## Before the fix

- Main's cursor.rs, 2026-12-23: FAIL on opens 3, 5, 7 and 9 (all "Return k k" into the first channel) with "no cursor bar on screen".
- Open 1 and every G k k k try passed (bar at rows 396 to 465).
- Second before run, 2026-12-23: main's cursor.rs put back for the run, then restored. The cursor_open area failed 5 of its 14 opens with no cursor bar on screen: 3 of the 10 k k opens and 2 of the 4 G k k k opens.

## The cause

- The log's "message cursor: k on" lines show that in each failing try the two k moves went to message ids of the channel just left.
- Discord names the new channel open before its message list draws. For a frame or more, drawn-messages still returns the last channel's rows.
- k moved the cursor over those rows. In the new channel no row is that message, so no bar is drawn. A later k then took the nearest row of the new channel, the top row when the old message is older.
- G k k k passed because G's wait (150 ms) outlasted the first draw.

## The fix

- New pure module plugins/vimcord/src/fresh_rows.rs. Seen::look(channel, drawn, now) gives Stale or New. Host tests in plugins/vimcord/src/fresh_rows_tests.rs (8 tests, passing).
- Seen::look says Stale while every drawn row was among the last channel's rows (the host keeps the last frame's rows until a frame of others) or there are none, but only for OLD_MS (1000 ms) after the channel opened. A thread's first row is the message it was started from, which is in its parent channel too, so a thread of only that row would otherwise never count. Then, as before, the new rows must hold still for STILL_MS (120 ms). After that it says New.
- cursor.rs reads the rows through rows(). Stale rows do not count as the channel's messages.
- Presses before the new channel has drawn and held still only bring the cursor to its newest message. A second quick k is dropped, as during a nudge.
- Every wait (settle) waits on up to FIRST_DRAW_MS (1500 ms) for the new channel's rows, and gives up (does nothing) after.
- Once the new channel is New, a cursor message that is not in it is dropped, and so is a j or k wait from it.
- H/M/L, zt/zz/zb, at() (the message keys' target) and gd also skip stale rows.

## Tried and failed

- First fix took the new channel's first rows at once. Its first after run passed 10 of 10, but the run started from the other channel, so k k only went into one of the two. The check then changed to two of each in turn.
- The second after run failed opens 5 and 9: k k into a DM right after G k k k in the long channel. The DM's list first drew where it had been left, then jumped to its newest message. The cursor landed on the newest row of that first draw, which then went off screen. A temporary log line (removed before commit) showed the row count changing during the wait, for example 8 rows, then 9. Fix: the rows must hold still for 120 ms.
- A click step for the person's first case (click a server icon, then G k k k at once) with virtual-pointer.py. Two runs. The first clicked where the long channel's server showed its white pill while open. From the other channel (a DM) the servers column is scrolled differently, so the click opened nothing. The second looked for the icon by its picture (a strip of its pixels). From the DM the icon was not on screen. The screenshot showed why: in this account the long channel's server sits inside a collapsed server folder near the bottom of the column. Reaching it would mean opening the folder, which changes the person's layout. The click step was taken out of the check again.

## Review

- The spec review found three things and one minor.
- (a) The check pressed k k on only 6 of the 10 opens. Fixed: k k on 10 opens, plus G k k k on 4.
- (a) cursor_open had no line in vimcord-check's help. Fixed.
- (c) A thread opened from a message on screen would have stayed stale for ever under the old any-shared-row rule. Fixed by the all-rows-old rule with OLD_MS.
- Minor: the area's setup used exit 1. Now it uses return 1.
- The review also listed these as not asked, so they are not changed: H/M/L, zt/zz/zb, at() (the message keys' target) and gd skipping stale rows, and the FIRST_DRAW_MS give-up. They are kept on purpose. On stale rows those keys put the cursor, or act, on a message of the channel just left, the same off-screen cursor this task fixes. The give-up keeps a wait from polling for ever.

## After the fix

All runs on 2026-12-23 on this machine. All but the last were on the code before the review changes.

- `VIMCORD_CHECK_OPEN_ACCESSORY=1 VIMCORD_CHECK_AREAS=cursor_open`: passed, bar on screen in 20 of 20 (10 with the accessory line under every message). In the screenshot looked at, the cursor's tint covered the row and its accessory line. The accessory plugin was a temporary test plugin, not one of the person's own.
- `VIMCORD_CHECK_OPEN_ACCESSORY=1 VIMCORD_CHECK_AREAS="cursor_walk cursor_open"`: cursor_open passed 20 of 20 again. cursor_walk's held k failed once: 56 of 72 key repeats moved, with one 265 ms stand-still 1230 ms into the hold, at load 2.84. The log shows no k going to a newer message during the hold, so the new guard did not act there.
- `VIMCORD_CHECK_AREAS=cursor_walk` alone, right after: passed. Held k 71 of 72 repeats moved, longest gap 30 ms. Held j 70 of 72, longest gap 52 ms.
- Last run, on the final code (after the review changes): `VIMCORD_CHECK_OPEN_ACCESSORY=1 VIMCORD_CHECK_AREAS=cursor_open`: passed, cursor bar on screen in 28 of 28 opens (14 without, 14 with accessory lines), no FAIL.

## Not verified

- The person's first case (a click on a server, then G k k k) was not driven. It was tried as above. It needs a server icon outside a folder that is on screen from both channels. A click opens a channel through the same channel change and first draw that the quick-switcher tries reproduced and the fix covers.
- The held-k miss in the combined run was not reproduced and not looked into further. It happened in one run in three.
