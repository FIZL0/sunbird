# B126a: a held j or k is measured against the key repeats

Result: cursor_walk now measures a held k and j against the key repeats. It fails on main's vimcord, as the person saw. The repeats are lost in vimcord's waits, not in the repeater: every repeat reaches vimcord. vimcord waits because the rows the host reports as on screen (drawn-messages, crates/runtime-desktop/src/message_cursor.rs) are late or stale.

There is no after capture. The fix is B126b.

## Why earlier checks missed it

- B72 allowed 3 moves in 5 repeats.
- B94 counted messages (60 in 2 s), which the 3-messages-a-press speed-up reaches while repeats are dropped.

## What changed

- `scripts/dev-linux/check-cursor-walk.sh`: new `check_hold_stamps`. It times each 'message cursor' log line as it comes. It uses python3 and looks every 2 ms, because the log has no times.
- `scripts/dev-linux/check-cursor-walk.sh`: new `check_hold_count`. It gives presses, moves, the longest gap and when the gap began.
- `scripts/dev-linux/check-cursor-walk.sh`: new `check_hold_judge`. It prints the counts with the load and fails under 9 in 10 or over 100 ms.
- The gap runs from the first repeat to the release. Stops at either end are included. The 250 ms repeat delay is not a gap.
- The press counts as one of the repeats.
- The repeats are those due by the clock at 40 a second after 250 ms. They are not read from Discord, because main logs none. The trace found fired = due within 1.
- The hold is judged only in the long channel (more than 80 messages above the newest).
- A further 1 s k hold comes before the held j. It gives j room. Without it, j would reach the newest message and stand still.
- `scripts/dev-linux/check-cursor-walk.sh`: new `check_walk_box_shots`. Two live runs stopped before the hold. The guard that the typed #name did not go into the message box compared a strip reaching x 998. In a DM, the profile panel (x 969 to 998) changes on its own. The guard now compares the left 400 px, where a typed name starts. Screenshots showed the box was empty throughout: nothing was typed into it or sent.
- `scripts/dev-linux/check-cursor-walk-repeats-test.sh`: new. It has 8 cases on a made-up log. All 8 pass.
- `scripts/dev-linux/check-cursor-walk-test.sh` and `scripts/dev-linux/check-cursor-walk-late-test.sh` still pass.

## Before the fix (main's vimcord)

The check was run with the product code unchanged, on 2026-12-19, at load about 4. Both holds failed on main's vimcord.

- "held k: 72 key repeats (the press included), 36 moves, longest gap between moves 361 ms, 908 ms into the hold" FAIL on both.
- "held j: 72 key repeats (the press included), 60 moves, longest gap between moves 146 ms, 983 ms into the hold" FAIL on both.
- k moved 64 messages, so the old 60-message test passed it.

## Traced run

Temporary log lines were added to vimcord and removed before the commit. Load was 3.9 to 6.2. There were three holds: k 2 s, k 1 s, j 2 s.

- k: 56 of 72 moved, longest gap 209 ms.
- j: 65 of 72 moved, longest gap 184 ms.

| Step | What the trace shows |
|---|---|
| Repeater fires | 70 of 71 due, 30 of 31, 70 of 70. The period mean is 25.1 ms, so held.next = now + every drifts about 0.1 ms a repeat, under one repeat in 2 s. Worst lateness 5.1 ms, from waiting for unread input (3 times in all). |
| Fire to worker | Median under 0.1 ms, max 1.0 ms. |
| Worker to vimcord | Median 0.7 ms, max 3.4 ms. None lost. |
| vimcord, 2 s k | Of 71 presses, 26 moved nothing at once: 16 in waits begun because the cursor's row was missing from the rows reported, 10 in waits on the edge row for a nudge not drawn. |
| vimcord, 1 s k | 13 of 31: recheck 2 + count 5 = 7 for the missing row; recheck 3 + wait 1 + count 2 = 6 for the edge row. |
| vimcord, 2 s j | 11 of 71, all on the edge row. |
| List draws | A frame with new rows comes a median 11.5 to 11.8 ms after a scroll (p90 13 to 18 ms), max 141 ms. |

Some of these waits then land a move, so the moves lost are fewer than the counts above.

## The two longest gaps

- k, 208 ms from 1634 ms: the host took a frame of 13 rows without the cursor's row as the rows on screen. Then 16 frames of mostly 10 to 14 rows were drawn, and none replaced it. vimcord looked three times, 60 ms each (RECHECKS), and 8 repeats moved nothing. The frames of 14 different rows can only have been refused by the gap rule (Frames::has_gap). This was worked out from the code and not logged.
- j, 185 ms from 1103 ms: a tall row left 1 or 2 rows a frame. The frame was held back as too few (not more than half the rows before, whole_pending), while each new nudge restarted the 250 ms window (WHOLE). 7 repeats were lost.

## For B126b

- The brief's suspect (Along::Count, Recheck) is where repeats are dropped.
- The longest pauses come from crates/runtime-desktop/src/message_cursor.rs, which is not on B126b's file list.
- shortcuts.rs needs no change at this load.

## Under heavy load

The repeater does fall behind under heavy load. In one hold at load about 15, with Discord on its expired screen, it fired 56 of 70, and it waited for unread input 51 times. B100 meant it to do this.

## Tried and failed

- A second traced run was to log why each frame is refused. The machine rebooted before it reached the hold.
- On 2026-12-20 both the installed Discord and 2.0.1 show "Build expired". 2.0.1 is pinned in web/discord.json, its sha256 was checked, and it was run from a scratch copy with a copied data folder. Sunbird logs "build expiry: off".
- 2.0.101321 is not expired when run from a scratch copy, but Sunbird does not support it. List scroll and the command layer are off on it, so cursor_walk cannot run.
- One run at load 246 is not counted.

## Not verified

- The refusal reason for each frame (see the two longest gaps above).
- That a fixed vimcord passes this check live (B126b).
- The check's final form was run live once without the trace and once with it. It has not been run since the builds expired.
- j or k in a channel where k reaches the oldest loaded message would pause there (B111), and would fail this check.
- The wording changes after the spec review (the line now says "key repeats due"; a hold with no move prints its numbers; a NOTE when the long channel did not open) ran only through the offline tests.
- The long channel has more than 80 messages above the newest, as the task asked, but a vimcord that keeps up moves about 160 messages in 2 s. If Discord has not loaded more by then, the k stops at the oldest one and this check fails.
- shellcheck is not installed, so it was not run.

## Put back

The runs had put a traced vimcord.wasm in the Discord data folder's plugins. The clean build was put back. The screenshots, the copied data folder and the downloaded Discord were deleted.
