# T100: chain A on Discord 2.0.1

## Result

Chain A misses on 2.0.1 at its first step. The heap scan misses too. So `ringed_row` returns failed. There was no crash in the ring slot code.

The `dm_ring` check failed, but not because of chain A. `dm_ring` never calls the ring slot. It fails the same way on the installed build.

## What I did

- Downloaded 2.0.1 (linux x64) from `development/linux/x64/2.0.1/full.distro`, the URL in `web/discord.json`. Its sha256 was 1c12ce8e…, which matches. I unpacked it with `brotli -dc | tar -x --strip-components=1 files` into the session scratchpad.
- The 2.0.1 `discord-phoenix` has sha256 92f52aaf124a8708d3acd5cd288b2616997b01e168de6356a9649c2996b12e4a. Discord's log names it release 0.1.0-dev.20261202182935.gd033504 (native build 2498).
- The installed build, `~/.local/opt/discord-phoenix` (sha256 8eccb060…, the build R28 measured), was the control. Discord's log names it g66c2368.
- Each build ran on its own copy of `~/.local/share/discord-phoenix` in the scratchpad. Each run had its own `SUNBIRD_LOG` file. On its first start, 2.0.1 rebuilt the copy's cache ("schema version 10 is newer than this build"). That is why each build got its own copy. Discord was signed in for every run.
- Command: `VIMCORD_CHECK_AREAS=<area> DISCORD_APP=<dir>/bin/discord-phoenix LIBDISCORD_DATA_DIR=<copy> SUNBIRD_LOG=<log> sh scripts/dev-linux.sh vimcord-check`.

## Runs

1. `dm_ring` on 2.0.1. Failed at "j again: the DM after it opens". The window title did not change, so no DM opened. The first "j after 2" passed (12477 pixels of the DM list moved).
2. `dm_ring` on 2.0.1, again. Failed at the same step: "changed 430 pixels of the DM list (at least 1000): no row moved". "j after 2" passed (3638 pixels).
3. `dm_ring` on the installed build (control). Failed at the same step with the same numbers (3638 pixels, then 430). So this failure is not specific to 2.0.1. None of the three `dm_ring` logs has a "ring row" line. The keys `dm_ring` uses (1, 2, j, k, Return) never call `ringed_row` or `ring_row`. In vimcord, only the g g and G walks call `ringed_row` (`plugins/vimcord/src/press.rs`, the walk paced on the ring, B107). So this task's check cannot show chain A by itself.
4. `list_hold` on 2.0.1, so that chain A would run. Every walk's read logged "ring row: chain A missed (NoArray), and so did the heap scan (NoPage) in 8.7 ms" (9.3 ms and 9.7 ms on the next two). The walks fell back to their fixed pace (walking Up: 40 steps, Down: 100 steps). The servers pane held. G, g g, Ctrl-d and Ctrl-u passed. The first g g in the DM list and G in the DM list ran. The second "g g in the DM list: the ring goes to Friends" ended in Discord's panic "attempted to dereference an ArenaRef after its Arena was cleared" (gpui-pre arena.rs:257), the B115 panic.
5. `list_hold` on the installed build (control). Passed: "vimcord-check passed: no panic, every key had its effect". There was no "chain A missed" line, so chain A hit. The walks were paced on the ring: "walked Up: 5 steps in 5009 ms … (0 reads failed)", "walked Down: 24 steps … 21 of its batches moved the ring".
6. `list_hold` on 2.0.1, again. Chain A missed (NoArray) and the heap scan missed (NoPage) in 7.9 ms, at the first g g in the DM list. Discord panicked during that walk, with the same ArenaRef panic.

## Where chain A misses

At its first step. NoArray means the word at the static ROOT (0x18ae00a8 past the binary's base), or the array it points to, is not what R28 measured. Either there is no pointer there, or the chunk size is outside 8..0x1000.

The offsets are those of the 66c2368-era build (R28), as the module doc in `ring_slot.rs` says. So this miss was expected. F47a and T48 expected the checks to fail and the call to return failed, not crash. That part is now confirmed.

The heap scan is meant to work across starts. It also found no page: no main-arena chunk of size 0x4070 has a slot at 0x3fdc that holds a row key. So on 2.0.1 the page's size or the slot's offset differs too. I did not look for 2.0.1's offsets. That is new work, filed as a follow-up.

## Cleanup

I deleted the download, the unpacked build, both data copies, the logs and every screenshot folder. I did not open the screenshots, because they show private chats.

The check kept the two panics' logs and maps in `~/.local/state/sunbird/vimcord-check-panics/20261215-131651-*` and `20261215-132559-*`. Those are outside the worktree. They stay there for B115, as the check means them to.

## Not verified

- Chain A hitting on 2.0.1. It cannot hit with these offsets. Finding 2.0.1's offsets is filed as B124.
- Whether the B115 panic on 2.0.1 depends on the fixed pace. One control run on the installed build passed with the ring-paced walk. B115 saw 9 of 9 panics on that build earlier today. One run cannot settle it, so this is noted on B115.
- The cause of the `dm_ring` "j again" failure. Not looked into. It happens on both builds, and it is noted on T98.
- Windows and macOS. `ring-row` is Linux only.
