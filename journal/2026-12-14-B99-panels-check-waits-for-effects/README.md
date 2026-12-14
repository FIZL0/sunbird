# B99: vimcord-check's panels steps wait for each key's effect

Task: under load, 'k in the channels pane: the previous channel opens' failed (the title stayed as it was), and then 'twenty Ctrl-o did not go back to the channel before the folder setup' failed. Make the step wait for what it races instead of a fixed pause.

## Why B96's check missed it

B96 (and B96a) checked with `VIMCORD_CHECK_AREAS='cursor_keys panels' ... vimcord-check passes`, run once at idle load (about 1). Every step in the panels area read the title or the status bar once, after `check_step`'s fixed 1.5 s. At idle, Discord and vimcord always finish well within that, so the check passed. The failure only shows when the machine is busy. B96a's journal saw it while the load fell from about 280, and filed this task instead of fixing it.

## Before (main's code: check-panels.sh as of a28f2d31)

Five runs on main's code, at different loads:

1. `panels` alone, load about 80 (other slots' builds): passed.
2. `cursor_keys panels`: Discord was killed by a signal at launch (the other slot, B98, relaunches the same Discord). Not counted.
3. `cursor_keys panels`, load 78 to 155: the panels area passed. The only FAIL was 'z t' in cursor_keys, another area and another file.
4. **`panels` alone, load about 60 to 125 (60 busy loops on top of the builds): failed on main.**
   - `FAIL: 'Ctrl-l: back to the messages pane' left the status bar as it was`
   - `FAIL: 'Ctrl-h from the members pane' left the status bar unlike the messages pane's`
   - The screenshots show the cause. 1.5 s after the first Ctrl-l, the bar still said "2 channels". After the next Ctrl-l it said "4 members". So the first Ctrl-l was not dropped: it took effect after the step had read the bar, and the next steps compared against the wrong bar. That is the same pattern as the reported k failure: a fixed pause, and an effect that comes later under load.
5. `panels`, load about 140: Discord did not start (the debug shell did not answer in 60 s). Not counted.

The exact k failure did not show up in these runs. j/k passed in all four runs that reached it. What failed on main was the same kind of read after a fixed pause, in the same area and file (Ctrl-l), under the load the task names.

The Ctrl-o failure was first read as the same race (run 9 showed another cause for a Ctrl-o failure; see After). `check_folder_back` sends Ctrl-o every 1.5 s until the title matches. Under load a late Ctrl-o (Discord's Alt+Left history back) can take effect after the loop has already sent the next one. The title then goes past the channel it was looking for and never comes back. And if k had not taken effect yet when `check_folder_setup` read its starting title, the title the loop looks for was already wrong.

What it races: the pacer in `plugins/vimcord/src/channel_open.rs` cannot drop k, because k comes 1.5 s after j, past its 600 ms give-up. But Discord drops a channel open that comes while it is still opening the last one (task R37), and it changes the window title before it is done opening. So the next key has to wait until Discord has drawn the channel.

## The fix (scripts/dev-linux/check-panels.sh only)

- `panels_step title|bar <seconds> <what> <keys>`: runs `check_step`, then polls the title (or the status bar) every 0.2 s until it changes, up to the limit. A step waits only on what it reads, because the bar can change before the title (Return in the servers pane moves to the messages pane at once).
- After a title change, `panels_settle` waits until the window title and the screen (`check_main`) both stay the same for 1.5 s (six looks 0.3 s apart), up to the limit, before the next key. Both are needed: under load the title changed while the screen still showed the channel it left. A screen that never settles (animations) only costs the wait; it never fails the step.
- `panels_title_changes` and `panels_bar_changes` work like `check_title_changes` and `check_bar_changes` (same messages), but wait as above. Every title and bar step in the panels area uses them now, including j and k in the channels pane and Space backtick.
- Ctrl-o steps (`check_l_opens`, `check_row_back`, `check_folder_back`) wait up to 10 s for the title to change. Steps whose key can rightly leave the title alone (Return or l on a server folder, the folder setup's 1 j Return) wait up to 4 s.
- The "1 j: the ring moves to the next row" steps in `check_l_opens` and `check_server_opens` now wait up to 4 s for the screen to change (`panels_step main`) before l or Return.
- The limit is `VIMCORD_CHECK_EFFECT_WAIT` (default 10 s). Each wait runs by the clock (`date +%s`), in whole seconds, not by counting sleeps. `VIMCORD_CHECK_WAIT` was already taken by the lock wait.
- `check-lib.sh` (`check_step`, `check_title_changes`) is unchanged: other areas and tasks use it.

## After

Same command, `LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix VIMCORD_CHECK_AREAS=panels scripts/dev-linux.sh vimcord-check`, with 30 busy loops added on top of the other slots' builds:

- Run at load about 140 (140 busy loops plus builds): Discord did not start within 60 s. That is at launch, before any step. Not counted.
- after 2, load 58 to 52: **passed** ("vimcord-check passed: no panic, every key had its effect"). Ctrl-l / Ctrl-h passed ("status bar as before Ctrl-h", "status bar as in the messages pane"); j, k and the folder Ctrl-o passed.
- after 3, load 52 to 55: **passed**.
- after 4: the launch read the login screen ("Discord Phoenix is signed out") before any step. The shared log was overwritten by the other slot's launch before I could read why, and that later launch was signed in. Not counted.
- after 5, load about 52, first fix: FAIL "'Ctrl-o' did not go back to the channel before l". The screenshot's window title read "Friends - Discord" after Ctrl-o while the screen still showed the server l had opened. This led to the second commit: settle on the title and the screen together.
- after 6, 7, 8 (second fix): passed three in a row, at load about 52, 52 falling to 30, and 30 rising to 50. The other slot's builds ended during run 7, so 55 busy loops were added from run 8 on.
- after 9, load about 55: FAIL "'Ctrl-o' did not go back to the server the walk opened", then "'Space backtick: back to the channel before' left the window title as it was", then "twenty Ctrl-o did not go back to the channel before the folder setup". The screenshots show what happened. After "1 k Return" the title was back on the starting server (drawn, settled). One Ctrl-o (Discord's Alt+Left history back) went from there to Friends, and the screen redrew Friends. Every later Ctrl-o and Space backtick left the title on Friends. So this is not a late read: Discord's back history itself ended on Friends, with nothing behind it. Discord's log has no navigation lines to say why. Run 5 was the same: back from that server went to Friends. This fits the reported "twenty Ctrl-o" failure better than an overshoot. Not fixed here; filed as B100 (`agent-runner plan add`, after B99).
- after 10: read a login screen at launch (signed out) before any step. The other slot shares the Discord data folder and log; not counted.
- Third commit (review fixes: limits by the clock, 1 j waits for the screen), then at load about 57 (55 busy loops plus builds): after 11 `VIMCORD_CHECK_AREAS='cursor_keys panels'` (what B96a skipped) passed; after 12 `panels` passed; after 13 `panels` passed. Three in a row on the final code.

## Not verified

- shellcheck is not installed here. Only `sh -n` ran (it passed).
- The exact 'k left the title as it was' failure was never seen in these runs on main (j/k passed in all four main runs that reached it). The fix covers it by the same mechanism, which was seen failing in Ctrl-l.
- The Friends history case (run 9) is not fixed. It was seen in 2 of 9 runs with the fix that reached the server walk. Its cause in Discord is not known. It is B100.
- Another slot (B98) launched the same Discord data folder during these runs. Two runs were cut short by that (killed at launch, signed-out reading). Those runs are not counted.

All screenshots from these runs were deleted.
