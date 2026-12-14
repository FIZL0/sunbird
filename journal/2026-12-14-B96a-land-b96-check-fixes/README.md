# B96a: land B96's vimcord-check fixes

Why this task exists: B96 found vimcord was right and vimcord-check was wrong. '/' read a fixed strip at y 74 that Discord's "This build expires" banner now covers. H/M/L ran in a channel with only two message rows.

B96's journal landed on main, but its session ended with the two script changes uncommitted. The runner saved them on branch `leftover/B96` (commit ce1e4b96) and ticked B96 as part. So main still had the old check. B96a lands those changes, cherry-picked unchanged from ce1e4b96:

- `check_search_box_top` and `check_search_label` in `scripts/dev-linux/check-panels.sh`
- `check_rows_channel` in `scripts/dev-linux/check-scroll.sh`

See B96's journal for how they work.

## Reproduced on main

On this branch before any change (main's code, da73ac16), ran `LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix VIMCORD_CHECK_AREAS='cursor_keys panels' scripts/dev-linux.sh vimcord-check`, Discord signed in. It failed:

- "FAIL: '/' showed no 'in: <channel>' scope in the search box (or the box is not where check_search_label looks)"
- "vimcord-check failed"

That was its only FAIL. H and M passed that run. The channel Ctrl+K Return opened had enough rows; which channel opens depends on the run before, as B96 found.

## After

Three runs of the same command with the fix, in order:

1. At a load of about 450 on 16 cores (other slots' builds): '/' passed ("the search box shows a scope (in: this channel)"). check_rows_channel found 1 short message in the first channel, J, then three under a third of the list (213 px) in the next. But M and about fifteen pane/search steps failed with "changed nothing" or "left the title as it was", no panic: Discord too slow under that load. Not counted.
2. As the load fell from about 280: H, M, L, Space i and '/' passed, but 'k in the channels pane: the previous channel opens' failed, and with it 'twenty Ctrl-o did not go back to the channel before the folder setup'. check_rows_channel pressed no J in this run (three short messages in the first channel), so its channel change is not the cause. B96's before run on main had the same two failures. They pass at idle load (run 3), so the step races Discord; filed as B99 (normal, not critical: vimcord-check is not in the test gate and blocks no other work).
3. At a load of about 1: "vimcord-check passed: no panic, every key had its effect". check_rows_channel found three short messages in the first channel; H, M, L and H again moved the ring; z z had a short message (rows 156-333); Space i and Space n opened the inbox; '/' printed "the search box shows a scope (in: this channel)" and Space s g "no 'in: <channel>' scope: the whole server".

## Not verified

- The H/M failure B96 named did not show on main in this task's before run (the channel opened had enough rows), so only '/' was seen failing on main here; B96's journal has the M failure on main.
- Space i's failure from T72 was not seen again on main or after; as B96 says, likely state left by earlier areas.
- One passing run at idle load, not several. B99 covers the channels pane step under load.

All screenshots from these runs were deleted.
