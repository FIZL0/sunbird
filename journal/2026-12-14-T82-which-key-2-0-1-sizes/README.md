# T82: the which-key boxes on Discord 2.0.1 at sizes other than 1280x800 (2026-12-14)

Found: on 2.0.1 every which-key box opens and closes at 1024x700, 1024x600 and 1600x1000. The ? box's key hints fit in its bottom border at all three sizes, with short counts at 1024x600 ("↑ 11 ↓ 2 …", "↓ 13 …"). Ctrl-d and Ctrl-u scroll it and bring it back. The only failures were the two known false failures of the check script, filed as B103. A new bug turned up: Discord's purple "new messages / Mark As Read" bar is drawn over the top of the tall ? box. It is filed as B113 (low). No code changed.

## What I did

- Downloaded 2.0.1 (linux x64) from the URL in `web/discord.json`. Its sha256 1c12ce8e… matched the pin. I unpacked it into the session scratchpad.
- Ran on a copy of `~/.local/share/discord-phoenix`, so the person's install and data were not touched.
- Command: `VIMCORD_CHECK_AREAS=keys_page VIMCORD_CHECK_W=<w> VIMCORD_CHECK_H=<h> DISCORD_APP=<dir>/bin/discord-phoenix LIBDISCORD_DATA_DIR=<copy> sh scripts/dev-linux.sh vimcord-check`. "Discord is signed in" on every run.

## Runs

- 1024x700. Each box opened and closed: Space, g, z, `]`, `[`, y, Space v, Backspace, ?. Ctrl-d gave "the box shows other lines", and Ctrl-u gave "the box is back at its first lines". One FAIL: "Down with Space waiting reached Discord: the message list moved", though its watch counted 0 changes. That is B103 (2), which T60 saw on 2.0.100825. In the screenshots the hints sit inside the ? box ("↓ 9 more <esc> close ? close <c-d>/<c-u> scroll", and "↑ 9 …" after Ctrl-d). The `]` and Space boxes fit in the bottom right corner.
- 1024x600. The same single FAIL (B103 (2)). Ctrl-d and Ctrl-u passed. The hints fit with short counts.
- 1600x1000. Every box step passed. One FAIL: "Ctrl-d left the ? box as it was". That is B103 (1): the whole column fits, and the border shows no "↓ more". The hints fit.
- New bug, B113: at 1024x700 and 1024x600, Discord's "4 new messages since … / Mark As Read" bar paints over the ? box. It hides the box's title and one or two lines. The box is pushed onto `Workspace::render_overlays`, and the bar draws after it. At 1600x1000 the bar was gone by then, so no overlap showed there.

I looked at the screenshots (they show private chats). Then I deleted them, the download, the unpacked build and the data copy. None are committed.

## Not verified

- Whether B113's bar overlap also shows on 2.0.100825, or at 1280x800. This run used 2.0.1 only, and the bar shows only in a channel with unread messages.
- A clean pass of the whole keys_page area at these sizes. B103's false failures block it.
- Windows and macOS: the box is Linux only.
