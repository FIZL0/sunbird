# T102: retry the live honeypot check for the pane and list_hold moves

## What I did

- Reran T94's wrapper live: `VIMCORD_CHECK_AREAS="t94_count t94_above t94_list_hold" sh journal/2026-12-15-T94-real-honeypot/live-real-honeypot.sh`.
- The counts were the same as in T94: 87 servers, 1752 text channels, 9 honeypots by name, 0 by topic alone.
- It stopped at the wrapper's setup with "FAIL: [t94] no text channel listed just above the real honeypot". So the channel the task asks for (a name found once, below a text channel, with a 'do not type here' topic) is not on the account yet.
- I did not make the channel. AGENTS.md forbids account-mutating requests, so a person has to add it on a server they own.
- Screenshots of the run were deleted after the run, because they show chats.
- No repo code changed.

## Not verified

- The whole check: t94_above and t94_list_hold landing a move on a real honeypot. It needs the channel above, which only a person can make. Blocked until they add it. Then rerun the command above.
