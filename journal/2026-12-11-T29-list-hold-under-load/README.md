# T29: vimcord list_hold under load: the DM list G and the servers holds

## Question

Task T29 (vimcord, Vim keys for Discord Phoenix desktop). B82 skipped the list_hold check under load. T29 runs it: `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check` (the whole list_hold area) passes 3 times in a row beside 24 busy loops.

Earlier runs in B83 failed on 'G in the DM list' and on the servers holds under load.

Load note: the machine has 16 cores, and other agents' slots added load too. The loads are the ones the check printed. The busy loops count "24" was kept, but other slots' load varied the total.

## What I did

- Ran the full list_hold area from a clean scratch worktree at main's code, plus the fix below. B86's changes on this branch were not mixed in.
- Started 24 `sh -c 'while :; do :; done'` busy loops after the build, with a 60 minute timeout. Their pids were kept and killed after the runs.
- Ran the check 3 times in a row beside the loops (runs 6, 7, 8). Run 0 had no loops, and runs 1 to 5 are the failures and experiments below.
- Tried one change that did not help, and reverted it (see What tried and failed).
- Changed `scripts/dev-linux/check-list-hold.sh`. Details are in Findings. No vimcord code changed.

## Findings

- The cause of the DM list G failure is `check_dm_list_shift`. The ring was on the bottom DM row, and the wheel moved the list's rows exactly 16 pixels. B80 had already allowed for this with CHECK_DM_END_SLACK, which is 24 px of padding. But `check_dm_list_shift` compared the whole 288 px wide picture. Its right part, about 175 px on, is the page beside the DM list, which does not move with the list. So no shift ever matched, and the step failed with the ring on the end row.
- The fix: a new `CHECK_DM_LIST_ROWS_W=170`. `check_dm_list_shift` now compares only the list's own columns (the leftmost 170 px). Nothing else changed: the end rule (24 px) and the pixel bound are the same.
- Offline proof: a small harness in the scratchpad, not committed, ran `check_dm_list_shift` on run 4's and run 5's kept b and c pictures with an all-white mask. Main's file found no shift, so the step fails. The fixed file found 16, so the step passes as padding. The pictures were blurred crops, viewed locally, and deleted.
- With the fix, the live check met the same case in run 6: "the wheel moved the DM list's rows only 16 pixels (26672 pixels changed): its padding, the end row shows".

## What tried and failed

- Suspected the G walk's pace (8 Downs every 30 ms) under load, and gave G the batched pace of g g (40 keys every 200 ms, from task B85). Run 4 (load 23) and run 5 (load 27) failed the same step the same way. Reverted. G keeps its pace.

## Not verified

- Load 40 and above with the fix. Run 1's servers hold failure at load 40 was Discord itself stalling 430 ms. It was not run again at that load.
- The exact column of the divider (the 170 px cut) was read from pictures of this headless 1280x800 window only. A different window size or Discord layout would move it.
- macOS and Windows. The check is Linux-only.
- The busy loop count: the total load moved with other slots, so the loads are as the check printed them.
- Privacy: screenshots were looked at locally as blurred crops and deleted. None were committed.

## Results under load

Full list_hold area, 24 busy loops unless noted.

- Run 0, no busy loops, load 6: passed.
- Run 1, load 35-40: failed 'hold j for 2 s in the servers pane'. 11 changes in 17 polls (bound 12), with a 430 ms still stretch. The rest passed.
- Run 2, load 34: passed.
- Run 3, load 33-34: failed 'G in the DM list': "the wheel still scrolled the DM list (26672 pixels moved, more than its 24 pixels of padding)". This is the same 26672 figure as B83's run 1.
- Run 4, load 23, with the batched G pace (reverted): failed 'G in the DM list' the same way.
- Run 5, load 27, with the batched G pace (reverted): failed 'G in the DM list' the same way.
- Run 6, with the fix, load 29-33: passed. Its G printed "the wheel moved the DM list's rows only 16 pixels (26672 pixels changed): its padding, the end row shows".
- Run 7, with the fix, load 31-33: passed.
- Run 8, with the fix, load 28-29: passed.
- Summary: 3 passing runs in a row (6, 7, 8) beside 24 busy loops, at load 28-33. The task's check is met for these runs.
