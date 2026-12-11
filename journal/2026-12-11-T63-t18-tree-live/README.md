# T63: T18's jump check on T18's own commit tree, live

T50 ran today's main, not the literal T18 commit, so its check of T18 ran on newer code. This
session built and ran T18's commit itself.

## What I did

1. Checked out T18's commit de5dcda (2026-12-09, on main) as a detached worktree in the
   scratchpad. Built it in release (5m28s, sharing the s1 target folder), then ran
   `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check release` from it on
   headless sway, at load 38-46.
2. All eight list jumps passed, each with pixels outside what changes by itself (bound 1000):
   - Servers pane: G and g g 30169 pixels, Ctrl-d and Ctrl-u 22307.
   - Channels pane: G 40619, g g 21786, Ctrl-d and Ctrl-u 3350.
3. The run failed elsewhere, on bounds that later tasks changed for load:
   - Servers hold j: 8 changes while held. T18's fixed bound was 12; T19 and B83 replaced it with
     3 in 4 polls.
   - Channels holds: j 2 and k 0 changes, against "at least 6". B73 later made the channels holds
     a measure that never fails.
   - Servers hold k passed (14 changes). Both servers holds had 0 changes after release.
4. The scratch worktree was removed.

## Result

T18's jump check works as its commit stands, live: all eight list jumps pass on the ring-pixel
count. The holds failed only on bounds that later tasks set for load, not on T18's change. The
T18 tree's holds are expected to pass only at low load; that was not measured here.

## Not verified

- An idle machine. The run was at load 38-46 only.
- The T18 tree's holds at low load (see Result).
