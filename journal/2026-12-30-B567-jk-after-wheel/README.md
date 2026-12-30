# B567: no bar on the message cursor's row after a single j or k while Discord draws slowly

## Result

Partial. The main cause is fixed on Linux in the runtime, in crates/runtime-desktop/src/forced_frames.rs (new) and os.rs, not in vimcord. Under the same load a single j or k missed 8 to 12 of 69 looks before and 0 and 1 of 69 after. The one left has another cause (B567a), so the task's check, 3 runs with no miss, is not met.

The task guessed that the host tells of old rows and that vimcord needs another look after j or k. The trace showed another cause for nearly all misses, so cursor.rs, cursor_steps.rs and their tests are unchanged. Held keys and "never back from the first row" are untouched.

## Why T165's check missed it

It did not miss it. T165 ended partial: its runs already saw it (final2: "k after wheel down 3", 30 s or more from any stall), and it put such misses on B505. B505 fixed only the scroll keys and H, M, L.

T165's freeze.py runs used 4 busy loops on 4 processors, which probably made fewer frames late (not measured). With 30 loops on two processors each of the nine guests missed at least one look.

## Before the fix

Main's code (plugin and runtime), Linux, Microcord guest, with a temporary area mc_b567 (only mc_wheel_down_jk and the mc_wheel_k tries of scripts/microcord/wheel.sh, since removed). T165's freeze.py with 30 busy loops on two processors, no freezes, MICROCORD_LAG_MS=50, three guests side by side on processors 0,1 / 2,3 / 4,5.

It FAILS on main in all three: "missed: k after wheel down 5 put the cursor where 0 px of its bar show". 8 of 69 looks missed in the first round, 10 of 69 in the second and 12 of 69 in the third. Only temporary traces were logged. No main thread stall in them.

## Cause

In the screenshots of the misses that were looked at (3), the message cursor's row was on screen, without its bar.

1. The runtime's force_redraw set a deadline 100 ms ahead (FORCE_UNTIL). Only a frame that started before the deadline was forced (force_render).
2. A frame that started later reused GPUI's cached views, so the row was not drawn again and the bar stayed off.
3. A temporary trace in frame_detour, third round: in all 12 misses the first frame after the message cursor's last move started 105 to 454 ms after the ask and was not forced. Over the whole round 221 of 1330 frames were late.

## Fix

Each window owes one forced frame per ask (ForcedFrames), however late it starts, on Linux under Wayland and X11 alike. Frames within 100 ms are still all forced, as before. Unit test: each_window_draws_one_forced_frame_for_the_redraws_asked_before_it.

It helps every plugin's forced redraw, not only vimcord's.

## After

Same temporary area, load and guests: 0 of 69 missed, PASS in all three. One stall of 2.6 s in one guest.

## The task's check

Whole mc_wheel with the final code, 30 loops on two processors, no freezes, three guests: PASS in one, FAIL in two.

- j and k after a wheel: 1 of 69 missed, a k after wheel down 8 (0 px). In its screenshot Long 118 to 126 show, and the message cursor is on about Long 127 (estimated from its id), just below them. So this one is what the task guessed: B567a.
- One of 9 tries of gg, Ctrl-u, Ctrl-e, then j was 27 messages up, not 28. B505's final runs did not report it. Not traced, and not known whether this fix has a part in it: B567b.
- 0 missed of 66 after L, u and Ctrl-u, of 12 in #tall, of 18 after L, H and M as the first key, of 45 after d, Ctrl-d and Ctrl-f.

With no load: mc_hold, mc_tall, mc_wheel (0 misses) and mc_ends (0 of 10 gg, 0 of 10 G) PASS.

## Not verified

- The cause of the two misses left (B567a, B567b): not traced.
- X11 (same rule, not run).
- Windows and macOS: their forced redraw is other code with no such deadline. Not touched, not run there.
- clippy and rustfmt not run.

## Left over

~/.cache/sunbird/microcord-check.b567-* (disposable accounts only).
