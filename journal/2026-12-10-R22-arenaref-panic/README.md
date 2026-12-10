## Question

Task B80 (vimcord, Vim keys for Discord Phoenix) saw one panic in Discord Phoenix: "attempted to dereference an ArenaRef after its Arena was cleared" (gpui-pre arena.rs:257). It came right after `g g` in the DM list, at load 40-50, during `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check`.

Is the panic Sunbird's runtime (the queued key events of `send_key`, the focus jump, the list hooks), or Discord's own?

## What I did

- Ran 15 runs of `list_hold` beside 48 busy loops (`sh -c 'while :; do :; done'`), at load 50-94. One run started at load 1.3.
  - Batch A: 5 runs with the walk (G and g g left in).
  - Batch B: 5 runs with G and g g left out. `check_dm_list_jumps` was made to return at once, in a scratch worktree that was deleted after.
  - Batch C: 5 more runs with the walk.
- Read the check log for `panicked` in each run. The check fails on any panic line.
- Read the code path of `send_key` and the places where the runtime builds elements in the arena (see Findings).
- Mistakes: the first batch's logs were first written into the worktree by a relative path and then moved out. The busy-loop processes were killed by pid.

## Findings

- No panic in any of the 15 runs. Against that, B80 had 1 panic in about 3 runs, some of them not at this load.
- Reaching the step: `g g` in the DM list was reached in 4 of the 10 runs with the walk. The other 6 ended at `G` in the DM list, which scrolled the wheel by 26207-26672 pixels (B80's area; one of them also saw no ring move after `G`, 935 pixels). None was a panic.
  - In nearly every run the servers pane hold `j`/`k` got only 4-11 ring changes in 2 s where 12 are needed; that failure does not stop the run.
  - In 2 of the 4 runs that passed `g g`, a server's channel list then moved no ring for `g g`, Ctrl-d and Ctrl-u (B82).
- In the runs without the walk, none passed. Every run failed at the servers pane hold `j`/`k` (5-11 ring changes, 12 needed), because the load slows Discord's draws. No panic either.
- So at load 50 and up the check mostly fails for slowness, and the panic did not come back. Rate with the walk and `g g` reached: 0 of 4.
- Code read, not run:
  - `send_key` (`crates/runtime-desktop/src/shortcuts.rs`, `send_code`) puts the key on a Mutex-guarded deque and wakes GPUI's thread with a `wl_display` sync callback. So the events run on GPUI's own thread, in its dispatch, not between frames from another thread. It touches no arena.
  - The runtime does build elements in the arena inside hooks (`crates/runtime-desktop/src/views.rs`, `double_click.rs` `wrap_row`, `modal.rs`). Those are the only places a Sunbird `ArenaRef` could outlive a frame. None was shown to be involved.
  - `crates/sigs/src/locate/modal.rs` `interactivity_dismiss` relies on the same panic text as a marker when it scans Discord's code. So the message belongs to Discord/GPUI and is in its binary.
- Conclusion: not reproduced, cause unknown. There is no evidence either way against Sunbird's runtime. No fix is filed, since there is nothing to fix on this evidence. The check already fails the run and prints the panic line if it recurs.
- The log at `/tmp/sunbird-dev.log` is shared across agents' runs. Lines in it may come from another agent's run.

## What tried and failed

- All 15 runs were checked for the panic. None showed it.
- Batch B (no walk): every run failed at the servers pane hold. Its DM list jump steps (`G`, `g g`) were made to return at once, so they were not exercised and say nothing about the DM list.

## Not verified

- Whether the panic is Sunbird's. It was not reproduced, and no tool captured a backtrace.
- Load above 94.
- macOS and Windows.
- The hooks' arena use was only read, not run under a debugger.
- Privacy: the screenshots from the runs were never opened, and the 15 folders in `/tmp/vimcord-shots.*` were deleted.
