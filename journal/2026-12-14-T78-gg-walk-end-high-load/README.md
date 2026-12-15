# T78: does g g end in time at load 85 and up?

## Question

B98 skipped this check. Does Vimcord's g g still end its walk within vimcord-check's 15 s wait at a load of 85 and up?

If not, shorten g g's tail.

## Setup

File: `plugins/vimcord/src/dm_list_walk.rs`, with its tests in `plugins/vimcord/src/dm_list_walk_tests.rs`. The runner split the task's file list badly, so I fixed the task's text and files with `plan edit`. The work is one check, so I did not split it.

Command: `VIMCORD_CHECK_AREAS=list_hold SUNBIRD_LOG=<my own log file in the session scratchpad> LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix sh scripts/dev-linux.sh vimcord-check`.

My own log file keeps other slots' Discords from writing into the shared log. B98's run 2 lost its log that way.

Load came from a scratchpad script of busy loops. It added or stopped loops every 2 s. I stopped it by pid, found with `fuser` on its log file.

One mistake on my side: I started the load holder while another slot's vimcord-check held the lock. That would have loaded that slot's check. I stopped the holder and restarted it only after my check had the lock.

## Runs

- Run 1, load 85 to 117 during the g g steps. g g in the DM list (unchecked) ended 7.2 s after the step's wait. The next g g in the DM list ended 7.9 s after its wait, but FAILED: the wheel still scrolled the DM list 1814 pixels. The check stops at that failure, so the channels pane steps did not run.
- Run 2, load 88 to 97. All four g g walks ended, 7.2, 7.1, 7.3 and 6.7 s after the step's wait. 'g g in the DM list' passed (0 pixels moved). 'g g in the channels pane' passed.
- Run 3, load 87 to 91. The g g walks ended 5.9 and 6.4 s after the step's wait. 'g g in the DM list' FAILED: 8618 pixels moved. The channels pane was not reached.

In every run the log read "walked Up: 40 steps in" 12636 to 12864 ms. No walk hit the 15 s timeout ("logged no end of the walk").

The only other failures were the known servers-pane hold failures (T30).

## Result

g g ends well within the 15 s wait at load 85 to 117. The largest gap was 7.9 s after the step's wait.

So the tail is not shortened, and there is no code change.

B98's run 2 timeout was probably not a late walk. Its cause is still unknown, because its log was lost.

At load 85 and up, g g in the DM list still falls short of Friends. It failed in 2 of 3 runs. The pixel count shows the ring did not reach the end. This is a different problem from the walk's end. It is filed as B107. `plan add` first refused it because T78 itself matched as similar open work, so it was added again with `--force`.

## Not verified

- The channels pane g g at load 85 and up ran only once (run 2). The check stops at the first DM list failure, so the channels pane was not reached in runs 1 and 3.
- Loads above 117.
- Other window sizes.
- macOS and Windows. The walk is Linux only.

## Privacy

Screenshot folders from my runs were deleted unviewed. Discord's logs stayed in the session scratchpad. Nothing private is committed.
