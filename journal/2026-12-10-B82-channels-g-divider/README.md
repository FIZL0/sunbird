# B82: vimcord channels pane: G after j rang the pane divider

## Question

Task B82 (vimcord, Vim keys for Discord Phoenix desktop). In a server's channel list, G sometimes rang the pane divider beside the list (a tall blue ring right of the list) instead of the last channel. Then g g, Ctrl-d and Ctrl-u after it moved no ring. It was seen once, at load 25, in list_hold run 5 of task B80.

The check asked for: `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check` passes 'G in the channels pane' and the steps after it 3 times beside 24 busy loops.

## What I did

- Reproduced the failure on main's code. It is intermittent.
- Ran the baseline full list_hold under load. One run ended in Discord's arena panic (R22) after 'g g in the DM list', before the server part.
- Made a temporary check area (never committed) that ran only the server part: open a server, 2, j, G, g g, Ctrl-d, Ctrl-u. Ran 6 rounds at load 25-29. All passed.
- Added the DM list holds (hold j, hold k) before each round. Round 2 failed. G changed the ring (10490 pixels), but g g and Ctrl-d then changed 0 pixels. The screenshot showed the blue ring on the pane divider right of the channel list.
- Ran later temporary areas that walked j through a server's channels, with G after each step, with and without load.
- Tried six ring sequences on each refocus, in the DM list and in a server's channel list. Details are in the section below.
- Changed `plugins/vimcord/src/dm_list_walk.rs`, `press.rs` and its unit tests. Details are in the Fix line below.

Fix: `plugins/vimcord/src/dm_list_walk.rs` adds `refocus_rounds(pane)`. It returns 2 in the channels pane and 1 elsewhere. `press.rs` `refocus_list` runs `focus_pane_list` that many times. So G, g g, Ctrl-d and Ctrl-u after j in the channels pane each get the list's focus jump and Shift+Tab, Tab twice. A unit test, `the_channels_pane_rings_a_row_twice_when_the_focus_comes_back` in `dm_list_walk_tests.rs`, covers this.

Cost: two more focus jumps on a ring key right after j in the channels pane. Each focus jump is one F6 round trip, about 50 ms or more. The DM list's own steps, and the key 2, are unchanged.

## Findings

- After j, Discord gives the message box the focus. So G first puts the focus back in the list (`refocus_list` in `press.rs`). The steps are: focus jump to the servers list, focus jump to the channel list, then Shift+Tab and Tab to ring a row (task B75).
- Sometimes Tab then skips the list and lands on the sidebar resize handle. That is the pane divider. It is the same handle that B79 and R17 found Tab lands on when the row Discord rang last is not drawn.
- Why that row's tab stop is missing at that moment was not found.
- The failure is a race. It happens roughly once in 10 to 20 G presses after a j. It is most often the first G after a server was opened.
- The same key sequence passed in other runs.
- It also happened with no load. Once it came after 2 then a j that wrapped from the server's last text channel to the first. Once it came after a k. Once 2 itself rang the divider. Key 2 sends the same focus jump plus Shift+Tab, Tab.

## What tried and failed

- Pacing: the walk sent Shift+Tab and Tab itself. It sent them 100 ms after the focus jump and 100 ms apart, then waited 100 ms before its first step. Under load it still failed. In a 12-round run, round 4 failed: G, then g g and Ctrl-d moved nothing, and the ring was on the divider. Reverted. So pacing the Tabs is not the whole cause.
- Six ring sequences, tried on each refocus:
  - 0: Shift+Tab, Tab (main).
  - 1: Tab, Shift+Tab.
  - 2: the focus jump alone.
  - 3: Shift+Tab, Tab, Shift+Tab.
  - 4: Shift+Tab, Tab, then a second round of servers jump, channels jump, Shift+Tab, Tab.
  - 5: no servers jump first.
- In the DM list, 1, 2 and 3 rang no row, and g g after them moved nothing. 0, 4 and 5 worked.
- In a server's channel list, 3 always failed. 0 failed once, on the first try after the server opened. 1, 2, 4 and 5 never failed.
- Only 4 and 5 worked in both lists on every try. I kept 4, not 5. A second round starts clean from another list. After a first round that worked, it rings the same row again.

## Not verified

- That the second round always recovers. The failure is rare, about 1 in 10 to 20. The variant runs gave only a few tries of each. No try caught a first round failing and the second round then rescuing it on screen.
- The cause of the missing tab stop.
- The fix itself, against the bug: the failure is rare, so unchanged code might also pass 3 runs. The two rounds are backed only by the variant tries.
- The DM list gets the second round too: vimcord cannot tell it from a server's channel list (both are the channels pane). Two rounds worked in every DM list try, and the DM list steps of runs 3 and 4 passed with it.
- After the spec review, a second round that fails no longer marks the list as unfocused when the first round worked. This was not run live.
- macOS and Windows. The check is Linux-only.
- Privacy: screenshots were looked at locally, blurred and deleted. None were committed.
- The whole list_hold area passing 3 times in a row under load: runs 2 and 5 failed in the DM list's G and runs 5 and 6 in the servers pane holds, outside this task; filed as the follow-up B83.

## Results under load

The task's check, full list_hold, 24 busy loops each:

- Run 1: void. My earlier set of busy loops was still running, so the load was about 50. It failed on the servers pane holds (11 and 9 changes, at least 12 needed). It also failed on 'G in the DM list': the wheel still scrolled the DM list, 26672 pixels moved. That was before the server part.
- Run 2, load 27: failed on 'G in the DM list: the ring goes to the last DM'. The wheel still scrolled the DM list, 26672 pixels moved. This was before the server part. That step runs after 2, when the list already holds the focus, so the refocus changed by this task is not used there. It is the DM list walk under load, which is B80's area.
- Run 3, load 27: the whole list_hold area passed. That includes 'G in the channels pane' (7440 pixels), g g (2832), Ctrl-d (3515) and Ctrl-u (3515).
- Run 4, load 20-25: the whole list_hold area passed. Channels pane: G 7440 pixels, g g 2832, Ctrl-d 3515, Ctrl-u 3515.
- Run 5, load 29-38 (other slots' work came on top of the 24 busy loops): failed before the server part, on the servers pane holds (11 and 7 changes, at least 12) and on 'G in the DM list' (the wheel still scrolled the DM list, 28119 pixels moved).
- Run 6, load about 29: every channels-pane step passed (G 7440, g g 2832, Ctrl-d 3515, Ctrl-u 3515). The area failed only on 'hold j for 2 s in the servers pane' (10 changes, at least 12), a measure of the servers list under load.
- Summary: 'G in the channels pane' and the steps after it passed in all 3 runs that reached them (runs 3, 4 and 6), beside 24 busy loops. The whole area passed in 2 of them (3 and 4). The failures in runs 1, 2 and 5 are all before the server part, in steps this task does not change: the DM list's G walk and the servers pane holds under load. They are filed as the follow-up B83.
