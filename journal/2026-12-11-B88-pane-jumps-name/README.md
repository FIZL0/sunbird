# B88: two checks, one function name, the scroll area ran the pane jumps

B65 (commit 1be726b) put the list-pane jumps in `scripts/dev-linux/check-list-hold.sh`, and its
function `check_list_jumps` has the same name as the page-jump check in `check-scroll.sh`.
`vimcord-check.sh` sources `check-list-hold.sh` after `check-scroll.sh`, so the later definition
replaced the earlier one. T32 saw the scroll area fail on Discord 2.0.1 for this reason.

## What I did

1. Reproduced the clash before the fix, two ways.
   - Sourced `check-scroll.sh` then `check-list-hold.sh` in sh and ran `type check_list_jumps`.
     It showed `check-list-hold.sh`'s body, with `walk_step=check_step`.
   - Live: `VIMCORD_CHECK_AREAS=scroll sh scripts/dev-linux.sh vimcord-check release` on the
     unfixed branch. It failed on "G in the u after G pane: the ring goes to the last row",
     with "no ring moved" (the messages were at the newest, so G moved nothing). Then g g,
     Ctrl-d and Ctrl-u ran "in the u after G pane", and all four ran "in the d after u pane":
     they changed pixels, but they were the pane steps, not the page-jump check.
2. Fix: renamed the function in `check-list-hold.sh` to `check_pane_jumps`, and changed its two
   callers ("servers" and "channels") to match. Added a comment saying why the names must
   differ. No other file used the old name.
3. Checked after the fix: `bash -n` passes on both scripts. Sourcing both gives
   `check_list_jumps` from `check-scroll.sh` and `check_pane_jumps` from the other file.
4. Live run after the fix: `VIMCORD_CHECK_AREAS="scroll list_hold"` on headless sway at
   1280x800, load 6-12. It passed: "vimcord-check passed: no panic, every key had its effect".
   The scroll area ran "u after G" (1 change, at frame 1, jumped) and "d after u" (1 change,
   at frame 1, jumped). No pane steps ran in the scroll area. list_hold's eight jumps in the
   servers and channels panes ran under the new name and passed.
5. After the spec review, the brief's own check: `VIMCORD_CHECK_AREAS=scroll` alone, after the
   fix. It passed. "u after G": 21 frames, 1 change (at frame 2), jumped. "d after u": 19
   frames, 1 change (at frame 2), jumped. The whole output has no line with "pane" in it.
6. Screenshots of all runs were deleted unviewed. Discord Phoenix ran only inside the check's
   headless sway.

## Result

The scroll area again runs the page-jump check, and the pane jumps run under their own name.
Only `check-list-hold.sh` and its two callers changed.

Found while checking, not fixed here: `check_reply_bar` is also defined twice (in
`check-keys-page.sh` and `check-double-click.sh`). The later-sourced one wins. Filed as B91.

## Not verified

- Two runs after the fix (one scroll and list_hold, one scroll alone), not three in a row.
- Linux only, on this account's headless sway.
