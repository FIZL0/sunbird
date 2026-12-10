## Question

Task B80 (vimcord, Vim keys for Discord Phoenix). The list_hold check of `vimcord-check` failed under load with "'g g in the DM list': the wheel still scrolled the DM list (2192 pixels moved)".

The task guessed that the g g walk stopped short of Friends. Its paced walk sends 8 Ups every 30 ms, 60 steps. The task asked to make the walk go on until the end, or to pace it by Discord's draws.

## What I did

- Ran the baseline `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check` on the unchanged code, with and without load.
- Tried 20 extra slower steps, 100 ms apart, after the 60 fast ones. Ran three times under load. Reverted it.
- Looked at the screenshots from the failing and passing runs. Then deleted them.
- Changed `scripts/dev-linux/check-list-hold.sh`:
  - `check_dm_list_at_end` now also measures how far the rows moved.
  - New `check_dm_list_shift` tries shifts of 1 to 24 pixels (`CHECK_DM_END_SLACK`, the list's padding). It passes when one shift matches in all but `CHECK_RING_PIXELS` (1000) pixels. Like the plain test, it leaves out the pixels that changed by themselves in the second before the wheel (an animated avatar). That was added after the spec review.
  - It runs only when the plain pixel test fails. It takes about 2.4 s.
  - The pictures are taken with the pointer in the window's corner, so no row shows its hover look. The pointer goes over the list only for the wheel.
  - The plugin is unchanged.
- Tested `check_dm_list_shift` offline on a saved screenshot, shifted by hand.
- Ran at load 40-50 to see what happens at higher load.

## Findings

- In the failing runs and in the passing run, the ring was on the same row: the last DM.
- In the passing run the list showed 16 pixels of padding below that row.
- In the failing runs the row sat flush with the list's bottom edge, 16 pixels short of the list's end.
- Three wheel notches then moved every row by those 16 pixels. The check counts changed pixels, not distance. A 16-pixel move of every row is about 25000 changed pixels.
- So the walk did reach the end row. Only the list's padding was left unshown.
- The 2192 pixels in the task's g g failure is also a pixel count, not a distance. It is far fewer than the 25000 of a 16-pixel move at the bottom. So it could be a smaller move at the top, where the rows (Friends, Nitro, Shop) hold fewer pixels that change, or the hover look of a row changing under the pointer, which rested on the list in the old check. Its cause is not known. No g g failure was reproduced.
- The offline test found shifts of 4, 16 and 23 pixels exactly. It refused 0, 30 and 60. An upward 16 was found, and 60 was refused. With a 41x41 block of noise (a stand-in for an animated avatar) in the second picture, a 16-pixel shift was still found when the mask left the block out, and refused when the mask left nothing out.
- Not tested: a scroll past 24 pixels over rows that look alike could match some shift of 24 or less and pass wrongly. DM rows are about 44 pixels apart, more than 24, so a whole-row match cannot happen. A part-row match was not tried.
- At load 40-50 the walk really did stop mid-list once. The ring was at the top of the view and the list was far from its end.
- One run at that load ended in a Discord panic: "attempted to dereference an ArenaRef after its Arena was cleared" (gpui-pre arena.rs:257). It came right after g g. The panic is filed as R22.
- A run at load 50 passed both DM list steps with 0 pixels moved.

## What tried and failed

- Baseline, load 27: one run failed on G instead of g g: "the wheel still scrolled the DM list (25855 pixels moved)".
- Slower steps added to the walk, load 19-27: three runs failed the same way, on G, with 25855 or 26996 pixels moved. So pacing was not the cause. Reverted.
- One run at load 45 is not counted. Two sets of busy loops overlapped by my mistake.

## Not verified

- Whether g g's own failure in the task had the same padding cause. It was not reproduced.
- A stuck walk at load 40-50 is not fixed. That load is about three times the task's load.
- The new padding branch was never needed in a live run after the fix. In both runs below the list ended exactly (0 pixels moved), so the branch was checked only offline, on shifted screenshots.
- Server channel list under load is not fixed here: see B82 below.
- macOS and Windows were not checked. The check is Linux-only.
- Privacy: screenshots were viewed locally and deleted. None were committed.

## Results under load

With the fixed check and 24 busy loops, two runs:

- Run 4, load 19-23: the whole list_hold area passed. 'G in the DM list' and 'g g in the DM list' both scrolled no further (0 pixels moved).
- After the review fixes (the shift test leaves out pixels that change by themselves), one run without load (load 1.5): the whole list_hold area passed, both DM list steps with 0 pixels moved.
- Run 5, load 25: 'G in the DM list' and 'g g in the DM list' both passed (0 pixels moved). The area failed later, in a server's channel list. There G rang the pane divider beside the list instead of the last channel, so g g, Ctrl-d and Ctrl-u after it moved no ring. That is not the DM list, so it is filed as B82.
