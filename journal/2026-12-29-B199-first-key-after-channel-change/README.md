# B199: H, M and L work as the first key in a channel opened after another

## Result

Fixed on Linux. Files: plugins/vimcord/src/cursor.rs, a host test in cursor_steps_tests.rs, plugins/vimcord/README.md (what H does), scripts/microcord/wheel.sh, and the mc_wheel help text in scripts/dev-linux/check-microcord.sh.

## Before the fix

Main's plugin code plus the new look mc_wheel_first_keys, on Linux with the Microcord guest at 1280x800. It FAILS on main. In #tall, G k; open #long; wheel up 3; then the key. L, H, M, L, H and M each showed 0 px of their bar, so 6 of 6 looks had the message cursor on a hidden row.

"FAIL: L, the first key in #long after keys in #tall, put the cursor where 0 px of its bar show"

## Cause

rows() answers None on the first look after a channel change. fresh_rows.rs wants the rows still for 120 ms over two looks. to_screen_row took None as no rows and returned.

Second cause, found once the wait was in: L and M showed 48 px, but H showed 14 and 8 px. H took the first row drawn even when that row was cut off at the top. README.md described this as known behaviour. The check asks for 18 px with H too.

## Fix

A new wait, Then::Screen (spot, channel). H, M and L wait for the new channel's rows, up to FIRST_DRAW_MS (5 s), as j does, then take the row. The wait is dropped if another channel opened meanwhile, if another message cursor key was pressed, or if INSERT began. The last two came from the spec review.

H now mirrors L. Where vimcord has seen older messages (top_row from B197), H takes the second row. Where it has not, H takes the first row and scrolls a nudge up. At the channel's top the nudge should move nothing, from reading the code.

Host test: h_takes_the_first_row_only_at_the_oldest_message. The wait has no host test, as cursor.rs calls the host. mc_wheel covers it.

## Why earlier checks missed it

B196's check pressed L as the first key in #long, but #long was the first channel vimcord looked at. Seen::look counts the very first look as the open channel's rows, so there was no wait. No key had been pressed in another channel before. That check never pressed H or M.

B101's check holds only k and j, never L, u or a wheel, so it missed B196's bug. B196's journal has that bug.

## After

Full mc_wheel PASS, before the two review fixes:

- 0 of 6 looks after L, H, M (48 px each) found the message cursor on a hidden row.
- 0 of 22 after L, u, Ctrl-u.
- 0 of 4 in #tall.
- 0 of 15 after d, Ctrl-d, Ctrl-f.
- 0 of 11 after k.

vimcord's host tests: 236 pass.

Final code, after the two review fixes: full mc_wheel PASS again at machine load about 21, with the same counts: 0 of 6 (48 px each), 0 of 22, 0 of 4, 0 of 15 and 0 of 11. Host tests: 236 pass.

## Trade-offs

- H can scroll the list up a nudge. This also happens when H is pressed again and again at the oldest message seen, as L does downwards.
- With older messages above, H goes one row lower, even where the first row shows in full.

## Tried and failed

The first full run with the H fix FAILED 3 looks: L in #tall after wheel up 12, and L and M as the first key. Screenshots of the two first-key looks show #tall still open. Discord's main thread stalled for up to 43 s (per its watchdog's log), on a machine with full swap and heavy disk waits. So #long's link had not been handled when the key came. The L in #tall look fell in the same stretch of stalls. That the stalls caused it is likely, not proved. It passed in the next run. The runs before had no stall.

The first-key look now waits up to 60 s more for the channel's title (mc_wheel_open), and fails saying the channel did not open.

The very first build was killed for low memory.

## Not verified

- Windows and macOS.
- A real mouse or touchpad. Only the virtual pointer was used.
- The three ways the wait is dropped were not pressed on the real client, only read in code.
- H at the oldest message of a channel on the real client.
