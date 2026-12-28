# T151: vimcord's watch of the reaction picker can hang after a click closes it

2026-12-28, on branch task/T148 (combined with T148). Found during B187's check.

## Result

The watch hangs; it is not just late. In some starts of Discord vimcord cannot read what has the focus (`ringed-row`), and picker_watch.rs tells the close only from a focus it can read. Filed as B191.

Seen in 1 of 23 mc_react runs (load 20, no added sleep, on the emoji click): the log holds 130 lines "ring row: chain A missed (NoPage), and so did the heap scan (ManyPages)", 1 before the first +, 59 while the first picker was watched and 70 while the second was. More than one page looked like Discord's ring page, and the signature did not single one out. No close was told until a scan found one page again; from then on it worked. The runs without the failure that were looked at have no ManyPages line.

B187's one failure fits this (the close told only as Discord quit), but its log is gone, so that it was the same is likely, not proven.

## What was seen

mc_react's last step (the click outside Discord's reaction picker, mc_react_open_clicks in scripts/microcord/vimcord-steps.sh) failed once in 3 runs during B187: 1 s after the click the bar still said INSERT. The watch is plugins/vimcord/src/picker_watch.rs and press.rs watch_picker.

## Tried first, no failure

All with the same temporary 1.3 s sleep in the picker's act on Discord's thread as in B187, and temporary log lines of each focus change the watch reads (all removed).

- 5 plain runs of mc_react, 14 busy loops (load 21 to 23): all PASS.
- The outside-click step repeated 12 times per run: 2 runs with 16 busy loops (load 23 to 28), and 2 runs pinned to 2 cores with 6 busy loops there. About 50 clicks in all. NORMAL came at most about 0.45 s after the click (the click's own 300 ms wait plus at most 129 ms).
- The screenshot tool grim makes sway repaint, which may wake a Discord waiting for a frame, so the measuring may have hidden the fault. 3 more runs of 12 clicks (load 19 to 27) waited on vimcord's log line with no screenshot in between. The line was there within the click's own 300 ms wait every time (36 of 36).
- A fourth such run, pinned to 2 cores, never got vimcord on (FAIL: vimcord is not on). It says nothing about the question.
- One pinned run also failed the start step "opening #general by its link left the window title as it was" on the starved machine. Not this task.

In every round the focus went search box, then the button clicked, then the message box (key 0x100000001), and the watch closed on that. No read of the focus failed or stayed unknown.

By reading the code, not by seeing it: the watch would stay in INSERT for as long as the focus rests on a key it did not note before the +, or cannot be read.

## The change

After the outside click the step waits up to 10 s for vimcord's log line of the close, then up to 2 s for the bar (mc_bar_back), instead of one look after a fixed 1 s sleep. A late close passes. One never told fails, and says whether the picker is still open or the watch hangs. The log is waited on with no screenshot, so the wait itself cannot wake a hung Discord.


## Not verified

- That B187's failure had ManyPages too: its log is gone.
- The failure messages of mc_bar_back: not seen live.

## Spec review

The first version polled the bar with grim, which could have hidden the very hang, blamed the watch without looking whether the picker had closed, and also changed the emoji click's wait, which was not asked. All three fixed.

## Check

`scripts/dev-linux/check-microcord.sh mc_react`, temporary code out. The first version: 5 runs in a row, all PASS (load at the end 9, 10, 25, 31, 37). The final version (only the text of a failure message and a comment changed after): 5 runs, 4 PASS (load at the end 6, 3, 22, 24) and 1 FAIL at load 20, which is B191. Until B191 is fixed mc_react can fail in such a start.
