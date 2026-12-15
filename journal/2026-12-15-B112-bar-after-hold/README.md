# B112: no cursor bar after a held key on Discord 2.0.1

Fixed. On Discord 2.0.1 a held j's last move landed the cursor on the list's bottom row, which may be cut off, and nothing scrolled after it, so no bar showed after the hold. The list did not scroll to the row; the check did not read too early (it now looks for 3 s). A j or k wait that lands by the list's edge now scrolls a nudge after it. Three runs in a row on 2.0.1 passed after the fix.

## Cause

- Run e3 (before the fix) failed "j held: no cursor bar on screen in 3 s after the hold". The saved picture of the bar's column showed the pane frame line and avatars, no blue bar.
- Temporary per-press log lines in vimcord (removed before commit) showed the held j's last move was a wait landing: 3 rows at the held key's top speed, from the third of 6 rows drawn, onto the bottom row. Nothing was logged for 5 s after it: no scroll.
- A plain j or k move near the edge asks the list to scroll a nudge (cursor_steps' Along::Put with nudge). A wait that lands (Landing::Put in cursor.rs's land) never did. With speed 1 a wait lands one row past the edge row after the nudge drew, so it was not by the edge; at speed 3 it can land on the edge row itself.
- T81's run missed the bar after a held k, after a move that landed after release on a tall row just loaded. That run's log was not kept, so it is not proven to be the same path. It fits: a late landing on the edge row, with no nudge after.

## What changed

- `plugins/vimcord/src/cursor_steps.rs`: new `lands_near_edge(drawn, id, down)`. It says whether the landed row is within MARGIN (at most a third of the rows) of the edge the key went to, the same rule as a plain move.
- `plugins/vimcord/src/cursor.rs`, `land()`: after a Landing::Put, when the wait moved (rows not 0), the row is near the edge, and no nudge for these rows is on its way, the list scrolls a nudge (`nudge_list`).
- `plugins/vimcord/src/cursor_steps_tests.rs`: new test `a_wait_that_lands_by_the_edge_scrolls_after_it`, with e3's geometry (6 rows, a 3-row wait from the third lands on the bottom one). The test's stand-in list now nudges after such a landing too, as cursor.rs does. All 163 host tests pass (`cargo test -p vimcord-host-tests`).
- `scripts/dev-linux/check-cursor-walk.sh`: new `check_hold_bar_after`. After every hold it saves the bar's column only (check_cursor_bar's 40 px strip) as `<key>-held-after.png` in the check's screenshot folder. The check fails as before when the bar is not there at the first look; then it looks again every 0.25 s for up to 3 s, and the fail line says which it was: "showed N ms later" (the list drew the row late) or "none in 3 s more" (it never scrolled to it), with the picture's full path.
- `scripts/dev-linux/check-cursor-walk-late-test.sh`: 3 cases for it (bar at once, bar 1 s late, never). They check the first look's result, the "showed 1000 ms later" and "none in 3 s more" wording, and that the picture is saved where the fail line says. Against main's copy they fail, because main has no `check_hold_bar_after`.

## How the check was run

- Discord 2.0.1 was downloaded from the linux-x86_64 URL in `web/discord.json`; the sha256 matched. It was unpacked into the session scratchpad and run on a copy of the data folder, so the older build could not rewrite the real one.
- Command: `VIMCORD_CHECK_AREAS=cursor_walk DISCORD_APP=<2.0.1>/bin/discord-phoenix LIBDISCORD_DATA_DIR=<copy> sh scripts/dev-linux.sh vimcord-check`

## Before (main's vimcord)

- e1 (load 22 to 66): bar found after both holds. It failed only the held k's rate (43 messages; it waited about 0.5 s at the oldest loaded message, which is B111's open question).
- e2: passed.
- e3 (load 24 to 66): FAIL "j held: no cursor bar on screen in 3 s after the hold". Held k 71 messages in 40 moves, held j 69 in 39.

## After (the fix)

- e4 (load 16 to 22): passed. Held k 68 in 39 moves, held j 68 in 35.
- e5 (load 10 to 25): passed. Held k 84 in 46, held j 83 in 45.
- e6 (load 15 to 18): passed. Held k 75 in 41, held j 75 in 44.
- e7 (load about 13, after the review fixes below): passed. Held k 63 in 38 moves, held j 63 in 34. Both bar-column pictures were saved, and the bar shows in the held k's one.
- The bar was found at the first look after every hold (no NOTE).
- The check's NOTE wording for late bursts changed after these runs (from B114's review). Nothing else in the code changed.

## Review fixes

- The review said the 3 s look loosened the check (a late bar would pass with a NOTE). A bar missing at the first look now fails as before; the 3 s look only says why.
- It said the picture was taken only when the bar never showed; it is now saved after every hold, as the task asked ("add one (bar column only)").
- The fail line now gives the picture's full path, not just its name.
- The test stand-in's direction now matches cursor.rs (rows >= 0).
- Kept against the review: the vimcord fix in cursor.rs and cursor_steps.rs (outside the brief's file list, but the bug is in vimcord: the check showed the list never scrolled to the row) and the offline test file.

## Not verified

- The after runs were at a lower machine load (10 to 25) than e3 (24 to 66), because the load fell during the session; e7 was at load about 13 too. No run at load 25 or more after the fix was made.
- T81's held-k case itself, since its log was not kept.
- shellcheck is not installed. The scripts were checked with `sh -n` and by running them.
- Clippy was run on the host tests crate and on the plugins workspace (vimcord), with no new warnings in the touched files.
- Only the bar-column picture was opened. The screenshots, logs, the 2.0.1 download and the data copy were deleted after use. A glob on `/tmp/vimcord-shots.*` used for the screenshot cleanup may also have removed other agents' screenshot folders (see B114's journal).
