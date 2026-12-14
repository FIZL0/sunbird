# B98: g g in the DM list stops short of Friends under load

## Question

In B93's live runs on 2026-12-14, the system load was 40 to 180 on 16 cores. g g's walk logged its end ("walked Up: 40 steps in 8011 ms"). But the DM list still scrolled 7504 and 8583 pixels up after it. Discord dropped Ups.

B89 gave G a slower tail for this reason. g g had none.

## Why B89's check missed it

B89's check was only 'G in the DM list', three runs in a row. It never judged g g.

B89 left g g's pace unchanged on purpose. Its batches already waited 200 ms. Its host test asserted that g g had no tail.

So nothing in B89's check could see g g fall short.

## Reproduction on main (before)

Vimcord code as on main. Command: `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check`. Discord was signed in on `~/.local/share/discord-phoenix`.

Load was held by busy loops of my own. A scratchpad holder script added or stopped loops every 2 s. I killed the loops by pid.

- Main run 1, the check's load readings 46 to 52: both g g steps passed. The DM list said "the wheel scrolls the DM list no further (0 pixels moved)". Only the servers-pane holds failed. That is the known load failure (T30).
- Main run 2, load 81 to 85: "g g in the DM list: vimcord logged no end of the walk in 15 s". This run is void. Another slot's Discord (B97's probe lines) wrote into the shared `/tmp/sunbird-vimcord-check.log` during the run.
- Main run 3, load 77 to 78: FAILED the way the person saw it: "FAIL: 'g g in the DM list': the wheel still scrolled the DM list (7509 pixels moved, more than its 24 pixels of padding), so the ring is not on its end row". The walk had ended 4.2 s after the step's wait. This is the before.

## Fix

File: `plugins/vimcord/src/dm_list_walk.rs`.

- g g now sends 25 batches of 40 Ups, 200 ms apart. Before, it sent 40 batches.
- Then it sends a tail of 15 batches, 500 ms apart (`UP_TAIL_STEPS`, `UP_TAIL_MS`). G has the same kind of tail.
- Left alone, the whole walk takes 12.5 s. Before, it took 8 s. The log now reads "walked Up: 40 steps in ~12600 ms".
- The walk still ends within vimcord-check's 15 s wait for the walk's end.
- At idle, the ring reaches Friends from the bottom of a DM list of about 150 rows in about 10 batches. The 25 fast batches cover that.
- Ups on the first row move nothing. Any key still stops the walk.
- Why 500 ms: waits of 200 ms and longer never made Discord panic (B85). A longer wait gives a busy Discord a frame or two between batches.

Tests, in `plugins/vimcord/src/dm_list_walk_tests.rs`:

- New test `gg_keeps_sending_batches_slower_after_its_first_ones`. It checks the pace, `wait_after` for fast and tail steps, and that total waits are over 8 s and at most 12.5 s.
- `gg_sends_its_ups_in_batches_with_a_wait_between` now counts all steps for the rows. It checks that the fast batches reach 300 rows.
- `cargo test --locked -p vimcord-host-tests dm_list_walk`: 7 passed.

## Fix runs (after)

Same command, with the fix built.

- Fix run 1, load 57 to 62: both g g steps passed. The walks ended 8.4 to 9.4 s after the step's wait.
- Fix run 2, check load 86 to 93 (system load 131 from other slots' builds): "g g in the DM list: the ring goes to Friends (unchecked)". There was no end of the walk in 15 s. Discord's log was overwritten by another slot before I read it. The cause is unknown. It may be a late walk, or the focus may not have reached the list, as in B93's run 2.
- Fix run 3, load 142 (other slots): the g g walk ended (12967 ms). 'G in the DM list' fell short by 29899 pixels. That is G's walk, which is B89's territory above load 73. It is not this task's.
- Fix runs 4, 5 and 6, load 52 to 54: 'g g in the DM list' passed in all three, with the wheel scrolling the DM list no further (0 pixels). 'g g in the channels pane' also passed in all three. This is the task's check. The walks ended 8.6 to 8.9 s after the step's wait. Only the servers-pane holds failed, the known load failure (T30).

## Other change

File: `scripts/dev-linux/vimcord-check.sh`, the sign-in check (T74).

The first run failed with "Discord Phoenix is signed out". Discord was signed in. Its summary line read "fully loaded at 2679 ms (friends)", and "session: signed in: READY" came 22 ms after it.

The check took any 'fully loaded' line without '(signed in' as signed out. Now 'signed in: READY' also counts as signed in. Only 'first screen (login)', a fully-loaded line that names login, or the keychain line count as signed out.

## Not verified

- Whether the 12.5 s walk still ends within vimcord-check's 15 s wait at loads of 85 and up. Fix run 2 timed out there, and its cause is unknown because the log was lost.
- G and g g above load 80, where Discord misses keys everywhere.
- A DM list much longer than this account's. Other window sizes.
- macOS and Windows. The walk is Linux only.
- How the longer g g feels to a person. The walk takes 12.5 s. Any key stops it.
- A signed-out Discord under the new sign-in check. No signed-out data folder was tried.

## Review

The spec review noted the sign-in check change is outside the task's files. It was kept: without it vimcord-check fails before any key on this machine, so the task's check cannot run. It also noted that g g still sends 40 batches in all. That is on purpose: Discord drops Ups sent before it draws, so the time between batches counts, not their number. The doc comments now say so, and give the measured margin in the check's 15 s wait.

## Privacy

Screenshot folders from my runs were deleted unviewed. Copies of Discord's log in the session scratchpad were deleted. None of this is committed.
