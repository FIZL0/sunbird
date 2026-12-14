Found: vimcord-check's z z step now needs a message shorter than half the list to prove the centring, but the live run could not start because Discord Phoenix is logged out on this machine, so nothing is verified on 2.0.1 yet.

Next: a person logs in to Discord Phoenix on this machine, then rerun the check on 2.0.1 before it expires (about 2026-12-17), or on the build that replaces it.

## What

- scripts/dev-linux/check-scroll.sh, new check_short_cursor: run in check_cursor_keys_steps after "H again". It presses k up to CHECK_SHORT_TRIES=15 times until the ring's row is shorter than half the list ((CHECK_LIST_BOTTOM - CHECK_LIST_TOP)/2) and wholly inside the list. A clipped part of a tall message does not count.
  - It prints the rows it found. If none turns up in 15 k, it prints a note and z z runs on the message as it is.
  - k (older messages) is used rather than j, since history above gives an unlimited supply of messages and j runs out at the newest.
- check_cursor_middle now prints "z z row span N px, under half the list (M px)", or a note that the span is not under half, so the centring proves little.

## Results

- Offline: the loop was tested by sourcing the script with check_cursor_bar and check_step stubbed.
  - A short bar after 3 k was found ("rows 300-360, under half the list (295 px), after 3 k").
  - A bar spanning the list, a bar clipped at the list's top, and no bar each took 15 k and printed the note.
- 2.0.1 was got from Discord's URL: discord.json no longer pins it for linux x64 (it pins 2.0.101321). Its sha256 1c12ce8e... matches B9's. It was unpacked into the session scratchpad, and the download and screenshots were deleted.
- Live: ran `VIMCORD_CHECK_AREAS="scroll cursor_keys" DISCORD_APP=<2.0.1>/bin/discord-phoenix scripts/dev-linux.sh vimcord-check` headless. Discord opened on its login page ("Welcome back!") with the banner "This build expires in 3 days" (seen 2026-12-14).
- No channel opened, so every step failed. check_short_cursor took its 15 k and printed its note, and z z failed with "no cursor bar on screen".

## Not verified

- The live check: z z row span under half the list on 2.0.1, and passing. It needs Discord Phoenix logged in on this machine (same as T41).
- 2.0.1 expires about 2026-12-17. After that the run may need a newer build, since check_list_edges only has edges for 2.0.1 and 2.0.100825.
- shellcheck is not installed on this machine. `sh -n` passed.
