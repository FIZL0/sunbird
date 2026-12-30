# B567a: a single j or k looks on for a slow Discord's late rows

## Result

Fixed on Linux, in plugins/vimcord/src/cursor.rs, cursor_steps.rs and cursor_steps_tests.rs. After a single j or k lands, vimcord looks on for up to 3 s. The task's check, three runs of mc_wheel under load, passes with no miss, and mc_hold and mc_tall pass with no load.

The host still tells of rows from before a wheel after the key has landed, and nothing looked again. B567's runtime fix (late forced redraws) stays as it is.

## Before the fix

Main's code plus a trace only, Linux, Microcord guest, load of T165's freeze.py with 30 busy loops on two processors per guest, no freezes, MICROCORD_LAG_MS=50, guests side by side on their own processor pairs. A temporary area mc_b567a in scripts/microcord/wheel.sh (since removed) ran 12 rounds of G, Ctrl-u 4 times, H, a wheel down, then k (8, 5 or 3 notches) or j (8 or 5), 60 looks a guest.

It FAILS on main in 3 of 4 guests: "missed: k after wheel down 8 put the cursor where 0 px of its bar show". 3 of 240 looks were missed (k after wheel down 8 twice, once with 7 px; k after wheel down 5 once). One more was missed in a try that was repeated for a stall.

## Cause

A trace sampled drawn_messages and the message cursor every 50 ms for 4 s after each single j or k. The k landed on the rows the host still told of from before the wheel. The rows on screen were told of only 1.4 to 2.2 s after the key landed. At first they came without the last one or two rows, then 0.1 to 0.8 s later whole. In the misses they had no message cursor row, or the message cursor was the last row, and nothing looked again.

The task had guessed this. H, M and L get a 1 s look (SCREEN_MS) after a scroll (B505), which would have been too short here.

## Fix

After a single j or k landed, vimcord looks on for up to 3 s (LANDED_MS, Then::Landed). When other rows come, it shows the message cursor again, draws every row, and waits until the rows stay the same for 0.4 s. If the message cursor's row is then not among them, or, for a key pressed on a row off screen, it is hidden at the edge the key came from, the key goes again from the message it was pressed on. It never moves back from the edge row it goes to. A held key gets no such look, and another key ends the look.

Tried and not enough: a look only after a j or k from a row off screen. It missed 1 in 182 looks (the run stopped early), in a j after a wheel down 8 whose row was still told of as on screen when pressed. So the look now comes after every single j or k.

The review found three problems, now fixed. After an ordinary j or k whose own nudge took its row to the edge, the look could have moved the message cursor a second message (now a key pressed on a row on screen goes again only when the message cursor's row is off screen). A j or k just after gg or G could have ended their scrolling. A j and a k that took each other back counted as a j.

Unit tests: a_k_that_landed_on_rows_from_before_a_wheel_goes_again and a_landed_j_or_k_never_moves_back_from_the_edge_it_goes_to. 242 tests pass. They cover the decisions, not the wiring in cursor.rs.

## After

Final code, no trace, same load, whole mc_wheel, three guests: PASS in all three.

- 0 of 69 looks after j and k missed.
- 0 of 66 after L, u and Ctrl-u, 0 of 12 in #tall, 0 of 18 first keys, and 0 of 45 after d, Ctrl-d and Ctrl-f.
- No miss in the 9 tries of gg, Ctrl-u, Ctrl-e, then j either (B567b).
- One main thread stall in each of two guests (2.6 and 2.7 s).

With no load, final code: mc_hold, mc_tall and mc_wheel (0 misses) PASS.

The version before the review's fixes, same load: mc_wheel PASS in three guests (0 of 69), and two guests of mc_b567a PASS with 0 of 120 looks missed, against 3 of 240 before. One more missed there in a try that was repeated for a main thread stall. mc_b567a was not run again after the review's fixes.

## Side effect

A wheel turned within 3 s after a single j or k can take the message cursor along. This was read in the code, not tried.

## Why B567's check missed it

It did not miss it. B567 saw it once and filed this task.

## Not verified

- Forced redraws on X11. The same rule applies, but the check's guest (sway) is Wayland only. Filed as T169: run the Microcord check with Discord on Xwayland.
- Windows and macOS. They use the same plugin code, not run.
- mc_touchpad was not run.
- rustfmt and clippy were not run.

## Left over

~/.cache/sunbird/microcord-check.b567a-* (disposable accounts only).
