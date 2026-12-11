# T52: T22's skipped check, B83 run 3's late ring after release, not reproduced

B83 run 3 showed the ring moving 436 ms after k was let go. T22 could not run the check that
shows whether the after-release slack covers that lag, because the case did not come back in 24
holds over 8 runs. This session added more holds to see if it comes back.

## What I did

1. Run at load 31-35, on today's main: servers holds j and k, with
   `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check release` on headless sway.
   0 ring changes after release in both. Hold k: first change 0 ms after the press, longest
   stand-still 84 ms.
2. Run at load 59-62, on today's main, with the stand-in icon on screen (see T51): j and k had
   0 changes after release. Their longest stand-stills were 1133 and 1441 ms, so the after-release
   slack would have been 600 ms, its cap.
3. Run on the T18 commit tree (task T63) at load about 40: servers holds j and k had 0 changes
   after release. That tree has T18's older code, so these 2 holds are not in the count below.
4. A third run on today's main at load 52-55, the stand-in icon on screen again: j and k had 0
   changes after release (j's longest stand-still 1054 ms, so a slack of 600 ms again).
5. Today's code: 6 more holds from these 3 runs. Counting T22's 24 holds over 8 runs, that is 30
   holds over 11 runs. None had a change after release. The 436 ms case did not come back.

## Result

Not reproduced, and the check could not be run. So the after-release slack is still not shown to
cover a 436 ms late ring. Next idea: a fault-injection run, delaying the runtime's release
handling or sending a sway repeat late, to make the ring move after release on purpose. Then
check that the slack covers a lag the check saw while held.

## Not verified

- Whether the 436 ms case happens at any load. 30 holds since T22's change (load 15-62) showed none.
- The fault-injection run. It has not been done.
