# T86: live vimcord-check of look, panels, list_hold and big_server_hold next to a honeypot channel

## What I did

- Task: B110 and B118 skipped a live vimcord-check that has a honeypot channel next to these four areas' moves. The account has no such channel there. Only the offline stand-in test (`check-honeypot-test.sh`) covered it.
- No account change. Creating a #do-not-type channel would be an account-mutating request, and AGENTS.md forbids that.
- Instead, a wrapper, `live-honeypot.sh` (kept in this folder), runs the real `vimcord-check` in headless Discord with a stand-in honeypot:
  - It sources `dev-linux.sh`'s setup and the check files from the worktree.
  - It adds a harmless name (here `general`) to `CHECK_HONEYPOT_NAME`.
  - It adds wrapper-only areas:
    - `t86_open_server` opens the first server below the DMs, so look starts in a server channel.
    - `t86_arm` makes the channel the next `check_honeypot_leave` opens into a stand-in.
    - `t86_hit1` and `t86_hit4` make the channel the 1st or 4th `check_honeypot_moved` lands on into a stand-in, as if the move had landed on #do-not-type.
    - `list_hold_server` runs list_hold's server steps alone.
- Stand-in names are only regexes. Channel names are never printed.
- No repo script changed.
- The wrapper is run from the repo's root: `VIMCORD_CHECK_AREAS="..." sh journal/2026-12-15-T86-live-honeypot-areas/live-honeypot.sh general`. It takes dev-linux.sh's setup as the lines before dev-linux.sh sources vimcord.sh, not by line numbers.
- A stand-in is marked when the move has landed, before the area's honeypot look. So the runs show what each area does after a move lands on a honeypot: it says so, moves on or leaves, and presses no key of its own there.

## Runs

The run logs are not kept: they are the account's own check output. The lines quoted here are from them.

- Run 1 (areas look, panels, list_hold, big_server_hold; stand-in `general`):
  - look passed. No stand-in was next to its moves.
  - panels: `]u` landed on a stand-in and it said "not safe ... moving on". `[u` moved away. No key was pressed there.
  - list_hold hit the known B115 panic at "g g in the DM list: the ring goes to Friends" (ArenaRef, arena.rs:257), before its server steps.
  - big_server_hold did not run.
- Run 2 (`t86_arm`, look, `t86_arm`, panels, `list_hold_server`, big_server_hold): passed.
  - panels: "Space backtick: back again" landed on the stand-in, the channel `[u` had opened and `t86_arm` marked. It said not safe and left with Ctrl+K to a channel that is no honeypot. Then the pane steps ran.
  - look started in a DM, so nothing was marked for it.
  - list_hold_server and big_server_hold had no stand-in next to their moves.
- Run 3 (`t86_open_server`, `t86_hit1`, look, `t86_hit1`, list_hold_server, `t86_hit4`, big_server_hold): passed with "vimcord-check passed: no panic, every key had its effect".
  - look: "Space `: back to the server" landed on the stand-in. It moved on with g t. Space m ran in the next server. g T went back onto the stand-in and it said not safe. Only move keys followed. check_look_walks' final leave opened another channel.
  - list_hold: j landed on the stand-in and it was left at once. 2 picked the channels pane in the new channel, and the jumps ran there.
  - big_server_hold: the stand-in was marked after both holds, where the held k ended, before the honeypot look that replaces the Escape step. The channels the holds passed through while held were not stand-ins. That look landed on the stand-in, and it was left with the quick switcher instead of the Escape step.
- So all four areas' honeypot handling worked live, at load 11 to 14 on 16 cores. In each case no key of the area was pressed in the stand-in channel.

## Not verified

- A channel that really is a honeypot (by name or topic) on this account. None exists, and making one would change the account. The stand-in goes through the same name test (check_honeypot_open's grep and check_honeypot_pick's JavaScript), but the topic path was not exercised live.
- Panels' other moves did not land on a stand-in live. Only `]u` and Space ` back did. Not run live: Return on a ringed server row, the channels-pane j and k, l, and the folder setup's opens. The offline test covers them.
- list_hold's full area live. Its DM-list g g still panics (B115), so its server steps ran alone through the wrapper.
- big_server_hold's first-channel case (a honeypot as the start channel, which fails the area) was not run live. The offline test covers it.
- Run 1's panic kept its log and maps under `~/.local/state/sunbird/vimcord-check-panics/20261215-040716-*`, as the check does for every panic. They stay there for B115.
- Screenshots of all three runs were deleted after the runs, because they show chats.
- Look's J to a DM and K back: DMs are never honeypots (the check only judges server channels, `#name | server`), so they cannot land on one. Only Space ` back to the server and g T did.
- In big_server_hold, a honeypot passed during a hold: only the channel where the held k ended was a stand-in.
- Spec review: done. Fixed: the wrapper no longer hard-codes the worktree path or dev-linux.sh's line numbers; the run logs were left out; the big_server_hold wording.
