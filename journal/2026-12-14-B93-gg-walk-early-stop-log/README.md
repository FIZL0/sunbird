# B93: why g g's walk logged no end under load

## Question

Under load, g g in vimcord's DM list or channels pane sometimes logged no end for its walk within 15 s. Which cause was it?

## Result

Answered which. In none of 5 signed-in runs did a walk end without a log line. When "no end in 15 s" happened, the walk never started. Discord did not move its keyboard focus to the channel list within 1.5 s, so the pane switch before g g failed.

The 3-runs check did not pass. Its failures had causes outside the walk's logging: a focus timeout under load, and g g falling short because Discord dropped keys under load. Filed as B98 (a slower tail for g g, as B89 gave G) and T74.

## What was already done

An earlier session made commit f41339ae, already on main. In `press.rs`, `start_walk` logs "walking Up: 40 steps" or "walking Down: 100 steps". `walked` logs "walk of <key> stopped after N of M steps in T ms: <why>" on every early stop: a newer walk, a key pressed, the pane changed, the mode changed, the list lost Discord's focus, or the key could not be sent. That session could not run live, because Discord Phoenix was signed out.

## This session

Runs used LIBDISCORD_DATA_DIR, with Discord signed in, except Run A. The system load was not raised by hand. Other slots kept the system load average at 40 to 180. The check's own per-hold readings were 22 to 73.

- Run A, no LIBDISCORD_DATA_DIR: every step failed on Discord's login page. The check runs Discord with a stand-in home (check_look_omarchy_home sets SUNBIRD_DISCORD_HOME). That Discord keeps its accounts and logs in ~/.config/discord-phoenix, which was made on 2026-12-14 and never signed in. The person's own launch used ~/.local/share/discord-phoenix, which was signed in. Filed T74 (critical): make the check use the person's data folder.
- Run B, LIBDISCORD_DATA_DIR set to ~/.local/share/discord-phoenix, system load about 150: login page again. Discord logged "secrets: keeping them in memory for this run only" and "the OS keychain is unavailable (no answer within 15s)". The cause was load, not the folder. Added to T74.
- Warm-up, load about 22: every walk logged its end (g g 8029 ms, G 5817 ms). 'g g in the DM list' failed. The list still scrolled 7504 px up after the walk, so the ring was short of Friends.
- Run 1, hold loads 46 to 73, system 115 to 178: 'g g in the channels pane: the ring goes to the first row' passed. The walk ended 5.6 s after the step's wait; the second g g ended 7.0 s after. 'G in the channels pane ... changed the window title' failed. The channel open sent by the j step before it landed late, during a 6.4 s Discord hang ("foreground hang ... active_ms=6392"). The walk did not cause it.
- Run 2, hold loads 39 to 42, system 117 to 124: 'g g in the DM list: vimcord logged no end of the walk in 15 s'. This is the B93 symptom, but the new lines show why. There was no "walking" line at all. Before it came "focus list: the focus did not reach the Channels list in 1.5s" and "cannot focus the DiscordList::Channels list: failed". So the `2` key's pane switch failed ('2: the channels pane ... left the status bar as it was'), and g g never started a walk. Discord was too slow to move its keyboard focus. The walk did not end silently.
- Run 3, hold loads 43 to 46: every walk logged its end. 'g g in the DM list' failed again, with the list still scrolling 8583 px. The walk's 40 batches of Ups ended, but Discord dropped some under load. The check stops at that fail, so it never reached the channels-pane g g.

One more start was refused at once with "Discord Phoenix is running", because another slot's Discord was up. It is not counted.

## Not verified

- The task's check: 'g g in the channels pane' passing 3 runs in a row at load about 55. It passed in run 1 only. Runs 2 and 3 stopped on earlier DM-list steps. The load could not be held at 55, because other slots moved it between 40 and 180.
- Why Discord picks ~/.config/discord-phoenix under the stand-in home. Not found; left to T74.

## Privacy

Screenshots from every run were deleted after looking, because they show private chats. None were committed.
