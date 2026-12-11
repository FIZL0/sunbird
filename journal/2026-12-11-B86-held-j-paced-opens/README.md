# B86: pacing the channel opens of a held j or k

## Question

Task B86 (vimcord, Vim keys for Discord Phoenix desktop). R37 found that a held j or k in a big server's channels pane sent one Alt+Down or Alt+Up per key repeat (72 in 2 s), and Discord applied about 3, so the channel moved about 3 rows. Can vimcord pace the opens so the channel moves as the key repeats, without opening anything after release?

The check asked for: `VIMCORD_CHECK_AREAS=big_server_hold sh scripts/dev-linux.sh vimcord-check` at load under 30, with the rows moved counted beside the opens from vimcord's log.

## What I did

- Reproduced the failure first on main's code, in a scratch worktree, with one temporary log line per open (never committed). At load 2, each 2 s hold (j, then k) sent 71 opens and the window title changed once. The check failed for both holds: "the open channel moved 1 rows (title changes); vimcord sent 71 opens". An earlier run at load 1, with a first version of the row count, said 2 rows for 71 opens, also failing.
- Added `Pacer` in `plugins/vimcord/src/channel_open.rs`. A press sends its open only when no open went before, or when the open channel differs from the one open when the last open went (`Sent::Moved`), or when the last open is at least 600 ms old (`Sent::GaveUp`, for an open that changes nothing, such as the end of the list or a row with no channel of its own). Otherwise the repeat sends nothing. Nothing waits or queues, so nothing opens after release.
- In `plugins/vimcord/src/press.rs`, every Alt+Down or Alt+Up in the channels pane goes through the pacer (`open_goes`). It reads the open channel with the host's `current_place()`, which on desktop is the store's selected channel, read through the write-ahead log. Every open sent is logged, for example "[vimcord] channel open sent: Alt+Down, 250 ms after the last (the channel changed)" or "(the last open left the channel as it was)".
- In `plugins/vimcord/src/lib.rs`, removed the dead_code allow on `channel_open`, which is used now.
- Added host tests in `plugins/vimcord/src/channel_open_tests.rs`, with a simulated Discord that takes an open only when it is not opening one, and changes the channel 240 ms later.
- In `scripts/dev-linux/check-big-server-hold.sh`, added `check_big_moved`. It counts the log's "channel open sent" lines since the hold began and prints them beside the rows moved. The rows are counted as the window title's changes while held and after release, each naming the next channel. It fails when 4 or more opens went and the channel moved fewer rows than half of them.

## Findings

- With the pacer, the store's open channel tracks what Discord draws closely enough to pace on. The simulated Discord shows the logic: a 2 s hold sends at least 7 opens, each one moves a row, and none goes after release.
- The opens went about 225 to 255 ms apart in most cases. A few gave up at 601 ms (one per hold at load 2, one in the load 17 run), and the next open then went.
- A tap after the channel changed opens at once. A second tap before it changed waits.
- The plugin has no access to the window title, so the store's selected channel (what the host gives through `current_place()`) is the signal the pacer uses. The title is only used by the check, to count rows from outside.

## What tried and failed

- Counting rows by the channel's place in the store's `list_channels` order (title before and after each hold, looked up by name). It gave "moved -23 rows" for 7 opens of j, because the store's order is not the order Alt+Down follows. Dropped. The extra step it needed (start from a known channel) was dropped with it.

## Not verified

- Loads 20 to 30: the loaded run had 12 busy loops and reached load 17 (other slots were quiet then). The brief asks for under 30, which 17 meets; higher loads within it were not run.
- Whether the store's selected channel can lag the drawn channel under heavier load. If it does, the 600 ms give-up sends the next open early.
- A real keyboard on the desktop. The check drives a headless sway with wtype, at a repeat of 40 per second after 250 ms.
- Shift+J and Shift+K (Alt+Down and Alt+Up outside the channels pane) are not paced. This was a choice: they were not in the task.
- A second quick tap within 600 ms, before the channel changed, now sends nothing. Discord dropped such opens anyway (R37).
- The single j from the text channel above the voice channels still opens the server's guide page. That is Discord's own channel order, as R37 found.
- macOS and Windows were not run. The check is Linux-only.
- Privacy: screenshots were not looked at for this task and were deleted. Discord logs were read only for vimcord's own lines.
- A fresh spec reviewer flagged the 600 ms give-up, the tap pacing and the pass rule as beyond the brief. Kept: each is part of pacing the opens. Without the give-up, a dropped open would stop the key for good, and the check needs a way to fail. Nothing changed after the review.

## Results

Load 2, first run after the fix: each hold sent 9 opens and moved 9 rows. The check passed.

Load 2, another run: 7 opens and 7 title changes per hold (6 while held, 1 just after release, 63 to 72 ms after). The check passed.

Load 17 (12 busy loops plus other slots): 8 opens and 8 rows per hold. The check passed.
