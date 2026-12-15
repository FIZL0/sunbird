# T81: cursor_walk on Discord 2.0.1

Found: on 2.0.1 check_cursor_bar's narrow 40 px column (CHECK_BAR_STRIP, from T59) finds the bar. Run 2 passed whole. Run 1 found the bar 1.2 s into both holds and after the j hold, but missed it once after the k hold. No code changed.

Next: B112 (low). It covers run 1's after-hold miss.

## What I did

- Downloaded 2.0.1 from the linux-x86_64 URL in `web/discord.json` (`development/linux/x64/2.0.1/full.distro`). The sha256 was 1c12ce8e..., and it matched.
- Unpacked it into the session scratchpad with `brotli -dc full.distro | tar -x -C <dir> --strip-components=1 files`.
- Ran on a copy of the data folder (`~/.local/share/discord-phoenix`), so the older build could not rewrite the real one.
- Command: `VIMCORD_CHECK_AREAS=cursor_walk DISCORD_APP=<dir>/bin/discord-phoenix LIBDISCORD_DATA_DIR=<copy> sh scripts/dev-linux.sh vimcord-check`.
- Load was about 23-24 on the machine. "Discord is signed in" on both runs. The long channel opened both times. T76 had B104 stop it, but this time it did not.

## Run 1 (failed)

- 20 k then 20 j, in order. 10 k then 10 j fast: 7 up and 9 back, in order.
- Held k, 2005 ms: about 71 repeats. 66 messages in 37 moves, and 1 move after release.
- Held j, 2006 ms: about 71 repeats. 85 messages in 45 moves, and 0 after release.
- One FAIL: `k held: no cursor bar on screen after the hold`. The bar was found 1.2 s into both holds, so those did not fail.
- The k move after release went onto a message right after Discord logged `chat row height differs from its slot ... slot=529`. That row is 529 px tall, in history just loaded. So the miss came after a late move onto a tall row that had not settled.
- The check took no screenshot after the hold, so I do not know what the screen showed then.

## Run 2 (passed)

- 20 k then 20 j, in order. 10 k then 10 j fast: 6 up and 5 back, in order.
- Held k, 2084 ms: about 74 repeats. 69 messages in 39 moves, and 0 after release.
- Held j, 2016 ms: about 71 repeats. 69 messages in 35 moves, and 0 after release.
- `vimcord-check passed: no panic, every key had its effect`.

## Not verified

- Why the bar was missing after the k hold in run 1. No screenshot exists of that moment, and it did not repeat in run 2.
- The screenshots, the download, the unpacked build, the data copy and the logs were deleted after the runs. I looked at no screenshot.
- shellcheck: no script changed.
