# T85: B109's live check: the box walk moves on from #do-not-type

B109 skipped its live check. This task ran it. With #do-not-type next in J order after a place with no message box, the box walk says the channel is not safe and moves on. The honeypot part passed.

## What I did

- Ran `VIMCORD_CHECK_AREAS=box sh scripts/dev-linux.sh vimcord-check` in the layout below.
- Log lines, in order: "-- J: try the next place", then "this channel is not safe to press keys in: its name reads like a channel where sending a message gets the account banned (do-not-type, honeypot); moving on", then "not probed; trying the next place", then "-- J: try the next place".
- No `i q` was pressed while #do-not-type was open.
- The screenshot on #do-not-type showed the empty message box (placeholder text) and vimcord in NORMAL. The next screenshot showed the next channel, #announcements, open.

## The layout

- A temporary scan area read every server's channel list from Discord's store (list_channels, a read). It was not committed.
- The account has 10 honeypot-named channels in 9 servers.
- In one server, #welcome is row 0 and #do-not-type is row 1. #welcome has no message box ("You do not have permission to send messages in this channel").

## How the state was set up

- A temporary setup area ran before box. It was not committed. A source line was added to vimcord-check.sh for it and removed after.
- GET /users/@me/channels (a read) found the account's one Discord system DM, which has no message box.
- The quick switcher opened the server with `*<full server name>`, which landed on #welcome, the server's last channel. Then it opened the system DM by name.
- Each step checked the window title and stopped the run when it did not match.
- Then box ran: `i q` in the system DM (no box), Space ` back to the server's #welcome (no box), J onto #do-not-type (skipped), J on.
- Only switcher text and box's own keys were typed. Nothing was sent.

## Tried and failed

- Run 1 was the scan alone (no box area); it passed.
- Run 2: `@discord` in the switcher searched only the open server's members, so the DM did not open. Setup stopped on the title check.
- Run 3: `*` and a short part of the server's name matched another server by fuzzy search. Setup stopped on the title check.
- Run 4, with the full server name and the plain DM name, reached the layout.

## Result

- The run as a whole ended with "FAIL: no place of 10 had a message box to type in". Every channel after #do-not-type in that server is read-only for this account, which never did the server's verification step (#welcome asks members to verify). The screenshot of #announcements showed "You do not have permission to send messages in this channel" (I did not look at the later ones before deleting them), and box's probe found no box in each channel the walk opened. The walk ran out of its 10 tries.
- That is the layout, not B109's code. A normal run starts in a channel with a box.
- Not filed.

## Found: B117

- The walk's honeypot test reads the title a fixed 1.5 s after a move key. Under load the title can change later. The test could then read the previous channel's title and call a honeypot safe.
- In these runs the title changed in time each time.
- Filed as B117.

## Code change

- None. No code changed in this task.
- Screenshots from all runs were deleted after looking.

## Left behind

- The quick switcher's most recent place and the last server are now in the server with the honeypot. That is the read-only channel where the walk stopped, not the honeypot itself.
- The next vimcord-check opens that read-only channel first. Box then goes on to the DMs as usual.

## Not verified

- B117's lag case was not reproduced live. The title was in time in every run here.
- The places area's half of B109 (J and Ctrl-i onto a honeypot) was not run live. The brief's check names only box. The offline test check-honeypot-test.sh covers it.
