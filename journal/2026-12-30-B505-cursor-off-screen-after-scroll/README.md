# B505: the message cursor's bar is missing after a scroll key while Discord draws slowly

## Result

Fixed for the scroll keys and H, M, L on Linux, in plugins/vimcord/src/cursor.rs and cursor_steps.rs. Under load Ctrl-u, d and L missed 41 of 99 looks on main and 0 of 99 with the fix. The whole mc_wheel still FAILs under that load, only for single j and k after a wheel (7 of 69 looks), filed as B567.

## Before the fix

Plugin code on main, Linux, Microcord guest, with a temporary area mc_b505 in scripts/microcord/wheel.sh (since removed): in #long three rounds of mc_wheel_pages Ctrl-u and mc_wheel_downs d, then in #tall mc_wheel_tall_l 8 six times. Run with T165's freeze.py with a freeze interval of 100000 s, so it never freezes: 30 busy loops on the same two processors as Discord, MICROCORD_LAG_MS=50, three guests side by side on processors 0,1 / 2,3 / 4,5.

It FAILS on main in all three: "missed: Ctrl-u, press 1 after G k k, put the cursor where 0 px of its bar show". 15, 15 and 11 of 33 looks missed: Ctrl-u 29 of 54, d 7 of 27, L 5 of 18. No main thread stall.

## Causes

From temporary traces in cursor.rs and in the runtime's message_cursor.rs (both removed):

1. The list drew 1019 ms after a Ctrl-u, but the wait ended after 400 ms with the same rows. This is the cause the task guessed.
2. When rows did come, the host's list at first still held the rows that the scroll took off screen (9, then 14, then 19 rows), the message cursor's among them. Nothing drew again, so it stayed so.
3. Often Discord drew only the rows the scroll brought in, once, as a frame of their own (for example 5 rows, none on screen before). The host cannot take that for the screen and told of the old rows for good (5 s and more), so no wait saw a change however long.
4. L in #tall after wheel up 8: the host told of 5 rows, though one tall message filled the screen. L put the message cursor on the fourth. Its own redraw corrected the list 505 ms later, but nothing looked any more.

## Fix

In plugins/vimcord/src/cursor.rs and cursor_steps.rs, the wait after a scroll key looks on for 5 s, and each look shows the message cursor again, which has Discord draw every row. With nothing new the looks come 0.4, 0.8 and then 1.6 s apart, so there are few redraws (next_look). H, M and L start the same wait, for 1 s. Another key that moves the message cursor ends it, as before.

Host tests: a_scroll_that_draws_late_takes_the_cursor_along (cause 3) and a_scroll_keys_wait_ends_once_nothing_new_comes; 240 pass. They cover the wait's decisions, not cursor.rs's own wiring, which only the client check runs.

The review found three problems, now fixed. After H, M or L the message cursor would follow a wheel for 5 s, which also weakened the B201 look (now 1 s). A wheel back after a scroll key could move the message cursor back to its old message (now a look with no other rows makes the found row the one it counts from). The last gap between looks was too long (now 1.6 s at most).

## After

The same temporary area and load, three guests: 0 of 99 missed, PASS in all three (with the version before the review's fixes).

Then the final code, whole mc_wheel, same load, three guests:

- 0 of 66 looks after L, u and Ctrl-u.
- 0 of 12 in #tall (L and Ctrl-y).
- 0 of 18 after L, H, M as the first key.
- 0 of 45 after d, Ctrl-d and Ctrl-f.
- j and k after a wheel down (3, 5 or 8 notches): 5 of 36 missed.
- k after a wheel up (1 to 8 notches): 2 of 33 missed.

No stalls.

With no load, final code: mc_wheel (0 misses), mc_ends (0 of 10 gg, 0 of 10 G), mc_tall and mc_hold PASS.

## Tried, not enough

Only waiting longer, and showing the cursor again when other rows came: L went to 0 of 18, but Ctrl-u still missed 21 of 54 and d 5 of 27 (cause 3).

## Left over

B567: a single j or k after a wheel can still land off screen under load (the 7 of 69 looks above).

Also: the bar shows after H or L pressed while the host still tells of old rows, but it may be on another row than the top or bottom one.

## Not verified

- Windows and macOS (same plugin code).
- That j and k's misses have L's cause (not traced).
- A wheel turned within 5 s after a scroll key: the message cursor goes along with it. Read in code, not tried.
- H and L taking the wrong row on a late draw: read in code, not seen.
- mc_touchpad not run.
- rustfmt not run.
