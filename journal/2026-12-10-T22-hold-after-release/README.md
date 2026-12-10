# T22: vimcord list_hold, the servers holds' after-release bound

## Question

Task T22 (vimcord-check list_hold, `scripts/dev-linux/check-list-hold.sh`). In B83's run 3, 'hold k for 2 s in the servers pane' failed at load 30. The ring still changed 436 ms after k was let go: 4 changes after release, where the bound is 150 ms. Every other run saw 0 ms.

Two questions:

- Does Discord apply queued repeats late under load, or does the poll catch a late frame?
- How do I make the after-release bound robust without letting a ring that runs on pass?

The check: both servers holds pass in 3 runs in a row at load 20-40.

## What I did

- Read the code in `crates/runtime-desktop/src/shortcuts.rs`. The runtime repeats a taken key on its own thread (the repeater, 40 a second). It stops only when GPUI's thread reads the key's release (keyboard_detour calls stop_repeat).
- Changed `scripts/dev-linux/check-list-hold.sh` (commits 28c09d2 and a786e88):
  - The after-release time is taken from the poll before the one that saw the last change. This is the earliest it could have come. It is new in `check_poll_before`.
  - The after-release bound is 150 ms plus a slack. The slack is the larger of the press-to-first-change lag and the longest stand-still between moves while held, capped at 600 ms. A ring that moves late after release may be late for as long as it was seen behind while held.
  - The 3-in-4 poll count counts only the polls while the ring moved: from the poll that saw the first change to the one that saw the last change before release.
  - New `check_hold_at_end`: after the held j, G; after the held k, g g. Each must leave the server list unchanged. This shows the hold reached the end. It catches a ring that stopped mid-list, which the narrower poll count would no longer catch.
  - The hold's output line now shows the first change's lag, the stand-still before release, and the after-release time from the poll before.
- Ran the full list_hold check under load after the change, in runs 3 to 8.

## Findings

- Discord can apply queued repeats late under load. The keys vimcord sends wait in a queue. That queue is handed to Discord only inside GPUI's dispatch of the keyboard queue (dispatch_sent). When Discord's thread falls behind, repeats fired after the real release still reach Discord and move the ring after release. So queued repeats applied late are real. This is from the code, not from a seen trace.
- The poll also adds lag. Each change is stamped with the time of the poll that saw it, taken before that poll's screenshot. So a slow screenshot never makes a change look later. But a change can be stamped up to one poll after it happened. That is about 60 ms apart normally, and 100-170 ms under load. Part of a late reading is poll granularity.
- The late changes were not reproduced. There were 0 changes after release in all 24 servers holds of T22's 8 runs, at load 15-48.
- The server list has about 12 rows. In every hold the ring reached the list's end 330-660 ms before release. This was shown by screenshots and by the ring standing still before release. So the after-release bound mostly watches a ring already at its end.
- The fewest bound (3 in 4 polls) failed in 5 of 10 holds at load 20-28 on main's code. It counted the polls taken after the ring had reached the list's end, which can see nothing move. Example: hold j had 8 changes in 18 polls, then stood still 620 ms before release with the ring on the last row.
- Press-to-first-change lag was 0-455 ms.
- The longest stand-still while held reached 512 ms at moderate load, and 1084-1324 ms at load 47.

## What tried and failed

- A first version also added the stand-still before release to the slack, for when the ring moved after release. The spec review pointed out that this stand-still is mostly the ring waiting at the list's end. It would have loosened the bound to about 750 ms. It was dropped in commit a786e88.
- Temporary diagnostics, and a loop that repeated the holds 4 times, were used in runs 1 and 2. They were removed.
- The fewest-polls rule on main's code failed 5 of 10 holds at load 20-28, as described under Findings. It was replaced by the rule above.

## Not verified

- B83 run 3's 436 ms case was never reproduced. So it is not shown that the new slack covers it. Its press lag and stand-stills were not recorded then.
- Whether a ring that runs on still fails. No build of vimcord that runs on was made to try it. It is argued from the rule (a steady ring's slack is about one poll), not run.
- The check asks for 3 passing runs in a row at load 20-40. That was not met cleanly. Run 4 printed 40.5-40.8, just over 40. Only runs 6 and 8 were inside the range. Runs 3 and 7 were at load 15-19. Run 5 was at 47.5-47.8.
- The whole list_hold area never passed. The B85 arena panic and the DM list start failures under load end the runs after the holds. That is not this task.
- macOS and Windows: the check is Linux-only.
- Privacy: screenshots were looked at as blurred crops locally and deleted. None were committed.

## Results under load

The task's check, full list_hold, with the busy loops that could be run. Load is as the check printed it. Extra busy loops are noted.

- Run 1, B83's code, load 27-29: hold j FAIL, 8 changes in 18 polls (the ring was at the last row 620 ms before release). Hold k passed, 21 in 30.
- Run 2, B83's code with diagnostics, 4 extra rounds of holds, 14 busy loops, load 20-25: 5 of 10 holds FAIL on the count (4, 7, 8, 8 and 11 changes). 0 changes after release in all.
- Run 3, final rule, load 15-17: j 12 in 15 and k 14 in 15 pass, ends pass. Then the B85 arena panic in the DM list's g g.
- Run 4, 10 busy loops, load 40.5-40.8: j 11 in 12 and k 11 in 15 pass, ends pass. Then "g g and Return in the DM list did not open Friends" (seen under load in B83 too).
- Run 5, 6 busy loops, load 47.5-47.8 (others' load rose): j 5 changes (still 1324 ms) and k 9 (still 1084 ms) FAIL on the count, as a held-back list should. Ends pass. Then "G in the DM list" FAIL, wheel still scrolled 26672 px.
- Run 6, no extra loops, load 35.7-37.9: j 11 in 13 and k 12 in 15 pass, ends pass. B85 panic later.
- Run 7, 8 busy loops, load 18-19: j 16 in 16 and k 16 in 16 pass, ends pass. B85 panic later.
- Run 8, 10 busy loops, load 22.6-26.0: j 13 in 15 and k 13 in 13 pass, ends pass. Then 'G in the DM list' FAIL, wheel still scrolled 26672 px (seen under load in B83 too).
- Summary: with the final rule, both servers holds passed in all 5 runs at load 15-41 (runs 3, 4, 6, 7, 8). Three of them were at load 22-41 (runs 4, 6, 8). They failed only at load 47.5 (run 5), where Discord stood still for over a second.
