# T115: the long channel first

Result: fixed. With VIMCORD_CHECK_LONG_FIRST=1, cursor_walk opens a channel with more than 80 messages before its walks. On Discord 2.0.1, the two j-walk steps that failed once in B127's run, and that R67 could not reach, passed in all three live runs.

## Task

cursor_walk skipped its slow walk and its fast bursts when Ctrl+K Return opened a one-message channel. So R67 could not re-run its two j-walk steps on Discord 2.0.1.

## Change

- New setting VIMCORD_CHECK_LONG_FIRST=1, off by default. It is documented in vimcord-check --help.
- After the first channel opens and the honeypot check, check_walk_long_first in scripts/dev-linux/check-cursor-walk.sh opens a channel with more than 80 messages. It uses check_walk_open_long, the same helper the held keys use. It is called from vimcord-check.sh.
- If no long channel opens, or the channel is a honeypot, the check fails and stops.
- CHECK_WALK_LOSE_FIRST is off while this runs and is restored after. That retry test is for the held k's opening, so it should not apply here.
- Offline test: scripts/dev-linux/check-long-first-test.sh. It covers the three cases: a channel opens, none opens, and a honeypot. It and the other check-*-test.sh files in that folder pass.

## Live runs

Three runs, one after the other, of `VIMCORD_CHECK_LONG_FIRST=1 VIMCORD_CHECK_AREAS=cursor_walk scripts/dev-linux.sh vimcord-check`. DISCORD_APP was a downloaded 2.0.1, with its sha256 matching web/discord.json. LIBDISCORD_DATA_DIR was a copy of the data folder.

- Run 1 moved from another channel to the long one.
- In runs 2 and 3, Ctrl+K Return had already opened the long one.
- In all three, "20 k then as many j: the same messages, in order, both ways" passed.
- In all three, "10 k then 10 j, fast: 9 up and 10 back, in order" passed.

So the two j-walk failures R67 asked about did not repeat in 3 runs on 2.0.1. The cause of the single earlier failure is still unknown. Three passes do not prove it cannot happen.

All three runs still exited 1, and only on the held key steps:

- Held k moved on 27, 59 and 52 of 72 repeats. The longest gaps were 538, 119 and 208 ms.
- Held j moved on 57, 67 and 67 of 72 repeats. 67 passes.
- In run 1, held k moved 46 messages, where 60 were needed. Runs 2 and 3 moved 129 and 121.
- No cursor bar was on screen after the held k in runs 1 and 3. In run 1 none was on screen 1.2 s into the hold either.

The repeat rate is open as task B126b. It is not part of this task.

## After the spec review

- The review found that the pick (check_walk_long_pick) could choose a honeypot, and the check then stopped instead of trying the next channel. The pick now passes over honeypots by name and topic, for the held keys too. The offline test runs the pick's own JavaScript in node against a stand-in Discord with two honeypots.
- One more live run with that change, on the installed Discord and a fresh copy of the data folder. It moved from another channel to the long one, and the slow walk and the fast bursts passed. It exited 1 on the held key rates only: held k moved on 53 of 72 repeats, held j on 62 of 72 (B126b).

## Put back

The downloaded build, the data copy, the logs and the screenshots were deleted. The person's own data folder was only read.

## Not verified

- The pick that passes over honeypots was not run on 2.0.1. The three runs there came before it.
- The setting with areas other than cursor_walk was not run live.
- The stops for no long channel and for a honeypot were tested offline only.
