# T51: T19's skipped check, a servers hold with an animated icon, live

T19 taught `check_strip_learn` in `scripts/dev-linux/check-list-hold.sh` the servers pane's
self-changing pixels, learned for 5 s before the servers holds. But no animated icon was ever on
screen, so the learning was never tested on one. This session tried to put one on screen.

## What I did

1. Run 1, on today's main, load 31-35:
   `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check release`, headless sway.
   No icon animated: the check logged "the server list changes by itself on 0 pixels". The whole
   area passed. Servers holds: j 16 changes while held, 0 after release; k 17 changes, 0 after.
2. A real animated icon would mean joining a server that has one, an account change the rules
   forbid. So I used a stand-in, `blink.py` (copied into this folder): a 40x40 GTK layer-shell
   square at x 16, y 300 over the servers pane, changing colour every 700 ms. Keyboard mode is
   none, so keys still go to Discord. It was started in the check's own headless sway
   (WAYLAND_DISPLAY=wayland-2) right after the check came up. A grim capture showed it on screen.
3. Run 2, with the stand-in, load 59-62: the check logged "the server list changes by itself on
   2704 pixels" and left them out of the holds. That is the 52x52 square plus its 6-pixel margin.
   Without the leaving-out, a square changing every 700 ms would never let the watch stand still
   for 3 s. Both servers holds saw 0 changes after release. G after the held j and g g after the
   held k: "the server list stayed as it was: the hold reached the end". The servers jumps passed:
   G and g g 28134 pixels, Ctrl-d and Ctrl-u 21045 (bound 1000).
4. In the same run both servers holds failed on too few changes while held: j had 4 changes in 11
   polls (needs 8), longest stand-still 1133 ms; k had 3 in 12 polls (needs 9), longest 1441 ms.
   The load was above the 20-40 range the bounds were set for (B83, T22). The stand-in covers
   about 1 of 12 rows, so it can hide a change or two at most; the long stand-stills say Discord
   fell behind. Run 2 then failed "G in the DM list" (the wheel still scrolled 28201 pixels), the
   known B89 at high load, which ended the area.
5. Run 3, after the spec review asked whether the stand-in itself made the holds fail: the same
   stand-in, load 42-55 (the machine never came down to 20-40). Again 2704 pixels learned. Hold k
   passed with the stand-in on screen: 11 changes in 11 polls, longest stand-still 144 ms, 0 after
   release. Hold j failed: 6 changes in 14 polls (needs 10), with one stand-still of 1054 ms at
   load 52. The square covers one row, about one key repeat (25-50 ms) of the ring's way, so it
   cannot make a 1 s stand-still; Discord fell behind. Every other step of the area passed,
   including G in the DM list, at load about 42. That was the only FAIL of the run.
6. Screenshots of all runs were deleted unviewed, except a 72x80 crop showing only the red square.

## Result

With a stand-in icon that animates (not a real server icon), in two live runs: the check learns
it (2704 pixels) and leaves it out, no servers hold saw a change after release, and a servers
hold passed with it on screen (run 3's k). The holds that failed, failed on stand-stills of over
1 s while held at load 52-62, which one covered row cannot make. The full area did not pass with
the stand-in on screen, because of those load failures.

## Not verified

- A real Discord animated icon (a GIF icon). Only the stand-in was used.
- A servers hold with the stand-in at load 20-40. The load stayed at 42-62 through runs 2 and 3,
  from other sessions' work, which this session cannot lower. No run without the stand-in was made
  at the same load to compare: run 1 was at load 31-35.
- An icon that stands still more than 5 s between changes. As T19 noted, that is not learned.
- No code or script change was made in this session.
