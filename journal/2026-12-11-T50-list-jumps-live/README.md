# T50: T18's skipped check, the list jumps' ring pixels, live

T18 made the list jumps (G, g g, Ctrl-d, Ctrl-u in the servers and channels panes) in
`scripts/dev-linux/check-list-hold.sh` count the ring's pixels outside what changes by itself
(a voice call timer, badges), in place of a checksum of check_main. It skipped "the T18 commit
alone, live", because its passing runs also had T17's channels-hold change in the same file.

## What I did

1. Ran T18's own check on today's main, not on a rebuilt 2026-12-09 commit. T17 touched only
   the channels-pane holds and a DM-opening step, not the jumps. Today's file still holds T18's
   `check_list_ring_moves` and `check_list_jumps` as T18 wrote them in substance. A 2026-12-09
   tree would test old vimcord code.
2. Run A, 2026-12-11: `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check release`
   on headless sway, load about 2 on 16 cores, no busy loops. Passed: "vimcord-check passed: no
   panic, every key had its effect".
   - Servers pane: G 26034 pixels, Ctrl-u 18544. Channels pane: G 2989, Ctrl-u 3593. The bound is
     1000 pixels. DM list G: 25362.
3. Run B, negative: in `plugins/vimcord/src/keymap.rs`, Ctrl-u in the channels pane was made to
   send no keys (one line in step_in's Channels arm). Run failed on exactly "FAIL: 'Ctrl-u in the
   channels pane: the ring goes back up to the first row' changed 0 pixels outside what changes by
   itself (at least 1000): no ring moved". It was the only FAIL. The servers-pane Ctrl-u still
   passed (17993 pixels). The keymap line was reverted and not committed.
4. Screenshots of both runs were deleted unviewed, since they show chats. Discord Phoenix was not
   running beforehand, so nothing was closed.

## Result

The check does what T18 said: list_hold passes on the jumps, and the channels-pane Ctrl-u fails
when vimcord sends nothing for it. No code or script change landed in this session.

## Not verified

- The literal T18 commit tree was not built and run (reason in step 1).
- Only this account, on headless sway at 1280x800.
- Load was only about 2. T30's loaded runs follow in the same session.
