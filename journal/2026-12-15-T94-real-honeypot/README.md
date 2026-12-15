# T94: live vimcord-check next to the account's real honeypot channel

## What I did

- Task: T86 ran the live vimcord-check with a stand-in honeypot, a harmless name added to the name test. It skipped a real honeypot channel (by name or topic) on the account, since making one would change the account.
- No account change. AGENTS.md forbids account-mutating requests, so no channel was made here either. T94 used the honeypot channels already on the account.
- A wrapper, `live-real-honeypot.sh` (kept in this folder), runs the real `vimcord-check` in headless Discord. It is like T86's `live-honeypot.sh`, but has no stand-in: `CHECK_HONEYPOT_NAME` and `CHECK_HONEYPOT_TOPIC` are used as the repo has them.
- It adds wrapper-only areas:
  - `t94_count` counts the text channels the name test, and the topic test alone, call honeypots. Counts only.
  - `t94_diag` lists, per honeypot by name, its row index, the kinds of the 3 rows above it, and whether its name is printable. No names are printed.
  - `t94_honeypot` opens the real honeypot with Ctrl+K "#name" Return, typing only once the quick switcher shows. It fails unless `check_honeypot_moved` calls it one.
  - `t94_above` opens the real honeypot, then Discord's own Alt+Up (which types no text) to the channel just above it, so j in the channels pane lands on it.
  - `t94_list_hold` runs list_hold's server steps from `t94_above`'s channel.
- Run from the repo root: `VIMCORD_CHECK_AREAS="..." sh journal/2026-12-15-T94-real-honeypot/live-real-honeypot.sh`.
- No repo script changed.

## Runs

The run logs are not kept: they are the account's own check output. The lines quoted here are from them.

- Run 1 (areas `t94_count t94_honeypot look`): passed with "vimcord-check passed: no panic, every key had its effect".
  - Count: 87 servers, 1752 text channels, 9 honeypots by name, 0 by topic alone.
  - The real #do-not-type-style channel opened. `check_honeypot_moved` said "not safe ... its name reads like a channel where sending a message gets the account banned (do-not-type, honeypot); moving on".
  - look's `check_honeypot_leave` said "the open channel is not safe to press keys in ... opening another one", opened a channel that is no honeypot, and look ran there.
  - No key of an area was pressed in the real honeypot. look's own moves (Space ` to the DMs and back, J) did not land on it: Space ` back returns to the channel the leave opened.
- Runs 2 to 4 and 6 (`t94_list_hold t94_above`, the pane run) stopped at the wrapper's own setup: "no text channel listed just above the real honeypot". Run 4's first try also had a shell quoting fault (an apostrophe in the JavaScript comment). It was fixed and rerun.
- Run 5 (`t94_diag`) showed why. Of the 9 real honeypots by name:
  - Those whose name is found once among all servers are all the first row of their server's list, so nothing is above them.
  - Those with a text channel above share their name with another honeypot, so the quick switcher cannot be sure to open them. The channel above has a name found in other servers too.
  - So no j move could be set up to land on a real honeypot without opening an unsure channel.

## Not verified

- A real honeypot by topic: none on the account (0 of 1752 text channels by topic alone). Making one changes the account, which AGENTS.md forbids. The topic path stays covered only by B106's node regex test and the offline test. A person could add such a topic to a channel on a server they own.
- A move of an area landing on a real honeypot: not set up, for the reason above. That covers panels' `]u`, `[u`, Space ` and Return on a server row, the channels-pane j and k, list_hold's j, big_server_hold's holds, and look's g t and g T. T86's stand-in runs and `check-honeypot-test.sh` cover those. The name test the stand-in used is the same one that caught the real channel here.
- big_server_hold was not run: it picks its own server, which holds no real honeypot next to its holds.
- Screenshots of every run were deleted after the run, because they show chats.
