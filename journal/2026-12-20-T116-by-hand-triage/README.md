# T116: the Try these by hand list, from 11 checks to 9

Goal: at most 10 (`by_hand_max`).

## What I did

- The list is the runner's state file `.runner/outcome/by-hand.json` in the main checkout (not in git). The runner has no command to drop one check, so I edited the file with the file editor. No repo code changed.
- Merged B126b's check into B86. B126b's check (hold `k` then `j` in a long channel on your own keyboard) was the same as the messages part of B86's check (held keys on the person's own desktop). B126b's entry is removed. B86's wording now says: in messages the cursor moves steadily and is still on screen on release; in the channel list and servers pane it moves one step per key repeat, and no channel opens after release. The reason for the wording: a held key in messages speeds up, so it can move more than one message per repeat (B126b's journal: about 98 to 105 messages in 2 s over 69 to 71 moves).
- Removed B123's check (press Agree on Discord's Terms of Service window if it still shows). The window covers Discord, so the live cursor checks could not pass whole while it showed. B126b's journal records `cursor_walk` passing whole five runs in a row on 2026-12-20 on the installed build, with the cursor bar on screen in screenshots during and after each hold. Those are the very steps that failed under the window. So the window is inferred to be gone, and the check is dropped as stale. Nobody looked for the window itself in this task.
- Kept unchanged, 8:
  - F35 (needs Windows, macOS and arm64 Linux; there is a Windows VM here, but the machine's access notes list no Discord login on it; the VM was not started to look).
  - B71 (mouse in a DM, and editing one's own message).
  - B74 (DM list on the person's own desktop; `g g` waits on B115).
  - T20 (opening a DM marks it read).
  - F38a1b (adds a real reaction).
  - F39b (depends on what the person's chats hold).
  - T93 (each try marks a channel read).
  - B127 (needs an Intel Mac).
- Kept B86, now merged as above. That makes 9.
- No shared tools are configured (`[run.tools]`) in `runner.toml`, the machine's runner config or `runner.local.toml`, so no check on the list was run. No live `vimcord-check` was run: Discord was running at the time, and the recorded runs already answered the one stale check.
- The file keeps `"triage": "T116"`. T109's journal says the runner drops that key once the task lands.

## Tried and failed

- None.

## Not verified

- Whether the run page shows the list with 9 checks. It is hidden until T116 lands.
- Whether the Terms of Service window is really gone from the person's Discord. It is inferred from B126b's runs and was not looked at.
