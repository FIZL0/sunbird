Found: on 2.0.1 the z z step had passed a blue circle emoji in a message off as a short cursor message; check_cursor_bar now looks only at the bar's own column, and the live check passes on 2.0.1 with a 48 px row.

Next: none.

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

## Second session (2026-12-14)

- Discord Phoenix was signed in this time, with LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix. The account lives there, see T72.
- 2.0.1 was downloaded again from the linux URL in web/discord.json. Its sha256 1c12ce8e... matched. It was unpacked into the session scratchpad.
  - It ran on a copy of the data folder, so the older build could not rewrite the person's real one.
  - The download, the copy and the screenshots were deleted after.
- Run before the fix (VIMCORD_CHECK_AREAS=cursor_keys, DISCORD_APP=2.0.1):
  - check_short_cursor printed "a short message for z z: rows 546-566 ... after 0 k".
  - z z then showed rows 156-698 ("note: z z row span 543 px, not under half the list").
  - The screenshots showed why. The cursor sat on a tall bot news post. Rows 546-566 were a blue circle emoji (x 463-482) inside it, in the same blue as vimcord's bar.
  - check_cursor_bar scanned the whole 1010 px wide CHECK_MAIN.
- Fix: scripts/dev-linux/check-scroll.sh, new CHECK_BAR_STRIP="355,0 40x780". check_cursor_bar now reads only a 40 px column round the list's left edge. The list is at x 372 on both builds, and the bar is drawn at x 374-376.
  - Checked offline on the saved screenshots with a grim stub. The emoji is no longer seen. The real bar still is (rows 156-163, 206-698 and so on).
- Run after, with B96's check_rows_channel also on the branch. That opens a channel whose newest three messages are short. It passed:
  - "a short message for z z: rows 178-225 ... after 2 k"
  - "Discord 2.0.1: list edges 157..748"
  - "the cursor's row middle is -14 px from the list's middle (rows 415-462)"
  - "z z row span 48 px, under half the list (295 px)"
  - "vimcord-check passed"
- Also on 2.0.100825, in B96's run: z z row span 72 px, row middle 10 px from the list's middle.
- M failed in the before run as well. That is B96: the channel showed only two rows. It is fixed there.

## Not verified

- check_cursor_bar is also used by the cursor_walk area (check-cursor-walk.sh). That area was not run again with the narrower column. Its bar is the same message cursor, at the same x, so it should see the same bar.
- shellcheck is not installed on this machine. `sh -n` passed.
