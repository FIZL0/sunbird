# B107: g g in the DM list at load 85 and up

On 2026-12-25 the task's check passes on main, 3 valid runs in a row, load about 87 to 97. No code change was needed in this session. The scrolled-short failure was not reproduced, not even with B98's old walk, so these runs do not prove which change fixed it. Everything below up to '## Privacy' is the 2026-12-14/15 record.

## Question

T78 (2026-12-14) found that g g still ends in time at load 85 and up. But the DM list still scrolled 1814 and 8618 pixels up after it in 2 of 3 runs. So the ring fell short of Friends.

Task: find a pace, or a check of the ring's row before the walk ends, that reaches Friends at this load. The walk must still end within vimcord-check's 15 s wait.

## Why B98's check missed it

B98's check ran at a load of about 55. There, Discord drew fast enough for 25 batches 200 ms apart and 15 batches 500 ms apart to reach Friends.

At 85 to 95, Discord drew a frame every 300 to 870 ms. These numbers are from Discord's own 'foreground hang trigger=late_frame active_ms=...' log lines. So batches came faster than frames. Nothing in B98's check ran at 85 and up.

## Reproduction on main (before)

Command: `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check`, with LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix and SUNBIRD_LOG set to a file in my session scratchpad.

The load came from a scratchpad script of busy loops. It read the running-task count in /proc/loadavg and added or stopped loops to match. It started once vimcord was on, and I stopped it by pid when the check exited. An earlier version started on another line and outlived two runs. Two runs, fix1 and fix2, then failed at start with 'The debug shell did not answer in 60 s', because the load was already 90 when Discord launched. Those two runs are void.

After each run that panicked, Discord relaunched itself in crash-report mode ('--ui-crashed') with my log path. I checked its environment and stopped it by pid. Screenshot folders were deleted unviewed.

Runs on main (load read by the check at 85 to 99 during the DM list steps):

- main1 (load still rising, about 50 to 69): FAIL 'G in the DM list'. The wheel still scrolled the DM list 1050 pixels. The check stops there, so g g in the DM list was not reached.
- main2 (load 93 to 99): FAIL 'G in the DM list'. No ring moved (0 pixels), and 18841 pixels were left. The log said 'cannot focus the servers list first: failed'.
- main3 (load 92): FAIL 'G in the DM list'. 26679 pixels were left.
- For main4 and main5 I let the check go on past G's end check. I changed it locally and did not commit it. I reverted it after.
  - main4 (load 90 to 93): G was short again (1244 pixels). Then 'g g in the DM list: the ring goes to Friends' FAILED with 'vimcord logged no end of the walk in 15 s'. Discord panicked during the walk ('attempted to dereference an ArenaRef after its Arena was cleared', gpui-pre arena.rs:257).
  - main5 (load 88): the unchecked g g before G panicked the same way.

So on main at 85 to 95 the task's check fails. But it fails by the panic and by G, not the way T78 saw it (scrolled short). The scrolled-short failure itself was not seen again.

## What I changed

Committed on task/B107, in plugins/vimcord/src/dm_list_walk.rs, press.rs and dm_list_walk_tests.rs.

- First try (commit d6b02ec6, now replaced): keep the fixed pace, but read the ring after each batch. End once it stays put. Go on while it moves, up to 15 s.
- Current: where `ringed-row` reads the ring, g g paces its batches of 40 Ups on the ring's row (`RingWalk`, `UP_WATCH`). After each batch it reads the ring every 50 ms (UP_POLL_MS) until the ring moves. Then it waits as long again as the move took. The wait is at least 200 ms (UP_SETTLE_MS, the wait that never panicked in B85) and at most 1000 ms (UP_SETTLE_MAX_MS). Then it sends the next batch.
  - A batch that moves nothing within 1000 ms (UP_STILL_MS) counts as still.
  - Three still batches in a row after a move end the walk (UP_STILL_BATCHES), so two batches a busy Discord dropped in a row do not end it short.
  - Five still batches end it when the ring never moved (UP_IDLE_BATCHES). That case means the walk began on Friends, or a busy Discord dropped the first batches.
  - A batch whose last read failed does not count as still: the next batch goes, and only the 15 s ends the walk.
  - The walk ends at 15 s whatever happens (UP_MAX_MS), so vimcord-check's step has room. That step takes about 5 to 7 s under load before its 15 s wait starts.
  - Where `ringed-row` fails (another Discord build), g g keeps B98's fixed pace.
  - G is unchanged.
  - The walk's log line now says why it ended, how many batches moved the ring, and the slowest move.
- A bug the live runs found: after the wait, the walk did not note where the ring was. So each next batch counted as moved at once, and batches still went every ~200 ms. Fixed in 7b8537aa, with a test that fails on the old code.
- Host tests: `cargo test --locked -p vimcord-host-tests dm_list_walk` passes 15 tests. They model a Discord that handles each batch one frame after it went (16, 300, 450 and 580 ms). The model moves the ring 15 rows unless it drops the batch. The tests check:
  - Friends is reached, and the walk ends, within 6 s at idle.
  - No batch is sent before the last moving one was handled, plus a frame.
  - Dropped batches, two in a row or the first four, do not end the walk.
  - Failed reads of the ring do not end it as on Friends; the time does.
  - The walk ends within 16 s for a list too long to reach.
  - 5 batches from Friends.
  - The bounds of the waits.
  - G keeps its fixed steps.

## Runs with the change (after)

fix3 (B98 code and the first try), fix4, fix5 and fix6 (ring-paced). fix5 and fix6 had temporary per-batch log lines, now removed.

Every g g walk panicked Discord, 8 to 11 s in.

fix6's log: Discord handled most batches within 50 to 300 ms, and some in up to 870 ms. After 21 batches (11 s) the ring was still moving. Ring keys are opaque (the id is in the high half and the kind in the low half, and ids are not in row order). So the rows per batch could not be counted.

## The panic

The panic is the main finding of this task.

It also happened with main's code at ambient load 8 (idlemain1). It happened with the change at load 17 (idle1). And it happened with main's files as they were at T78, before B101, B101a, B102 and B105, at load 90 (base1).

9 of 9 g g walks that ran on 2026-12-15 panicked (main4, main5, idlemain1, idle1, base1, fix3, fix4, fix5, fix6). Before that, R22 had 0 panics in 15 runs at load 50 to 94, B98 had 0 in 6 runs at load 52 to 54, and T78 had 0 in 3 runs at load 85 to 117 (2026-12-14).

The panic comes about 2.5 s into the walk at idle, and 8.4 to 11.5 s in under load. That is about when the ring nears the top of the DM list. So it looks tied to the top rows of this account's DM list now, not to the load or the pace.

Filed as B115 (critical). G's shortfall at this load is filed as B116 (low).

## Result

Not fixed. The task's check cannot pass while every g g walk panics Discord. G also fails before the g g step at this load.

B107 waits for B115. The ring-paced walk stays on the branch, unverified live.

## Not verified

1. Whether the ring-paced walk reaches Friends live at any load. Every live g g walk panicked before it ended.
2. Whether it lowers the panic at load, once the panic's own cause is gone.
3. The task's check (3 passing runs at 85 to 95). It is blocked by the panic and by G.
4. The scrolled-short failure T78 saw. It was not seen again, because the panic came first.
5. A server's channel list with the ring-paced walk.
6. macOS and Windows. The walk is Linux only.
7. The panic's backtrace. The frames are unsymbolized ('<unknown>').

## Review

The spec review found: a failed ring read mid-walk counted as a still batch (fixed: it no longer does); two dropped batches in a row ended the walk short (fixed: three still batches end it, five with no move); the stop line printed the fixed step count for a ring-paced walk (fixed); several test asserts compared constants and could not fail (removed, or replaced by simulated walks). press.rs is outside the task's listed files, but the walk loop lives there.

## Privacy

Screenshot folders from my runs were deleted unviewed. Discord's logs stay in the session scratchpad. Nothing private is committed.

## 2026-12-25: retest after B115, B116 and B185

Why retest: since B115 and B185, g g no longer walks Ups in the DM list where the runtime's scroll-at works. It wheels the list to its top and rings the first row, then checks the ring. B115 and B185 had not been run at load 85 and up (B185's Not verified says so).

Setup: command `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check`, LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix, SUNBIRD_LOG in the session scratchpad, code = main at 39f58680. A scratchpad steps file (given by VIMCORD_CHECK_STEPS, never committed) starts the busy loops after the servers-pane steps, waits until the 1-minute load average is 86, and prints the load around each walk; all the area's steps and pass conditions were otherwise the repo's. So the servers-pane holds ran at ambient load, and everything from the first key in the DM list ran under load. 16 cores.

Runs on main: main1, main4, main5 all passed the whole area ('vimcord-check passed: no panic, every key had its effect'), 0 'panicked' lines. Load printed around the walks: main1 90 to 93; main4 87 to 97 (above the 85-95 band for a moment: 96 to 97 around 'g g in the DM list'); main5 89 to 96. 'g g in the DM list': the wheel moved the list 0 pixels in all three. 'g g in the channels pane' passed in all three. Every g g walk logged 'walked Up by the wheel in N ms: the ring is on the first row', N = 2001 to 4693 ms, so well inside the 15 s wait. main2 and main3 are void: they never started, as another Discord Phoenix was open ('Discord Phoenix is running; close it first').

Control: to see whether this setup shows the reported bug, a temporary local edit (reverted, never committed) turned the wheel off (`by_wheel` false) and gave g g B98's fixed pace (`watch: None` for Walk::Up). The steps file skipped B185's 'went by the wheel' condition for these. Runs old1 (load 89 to 97) and old2 (load 87 to 97): both passed the whole area too, no panic; 40 steps in 12.6 to 12.9 s each, 0 pixels moved after 'g g in the DM list'. So neither T78's shortfall nor B115's panic showed today with the old walk. The failure was intermittent (2 of 3 runs in T78), and Discord or the account's DM list may have changed since; which is not known.

What follows: the task's check is met on main. That the wheel is what makes it pass is a reasoned conclusion, not shown: the wheel sends no batches of Ups that a busy Discord can drop on the way, and takes 2 to 5 s instead of about 12.7 s.

Host tests for the pace were already there, from this task's 2026-12-15 session, B115 and B116: `cargo test --locked -p vimcord-host-tests dm_list_walk`, 25 pass. None added.

State put back: the control runs had installed the old-walk vimcord.wasm in the real data folder; main's build was packed over it afterwards. Screenshots deleted unviewed.

### Not verified (2026-12-25)

- The reported failure itself: not reproduced, on main or with the old walk.
- A physical keyboard under this load (only wtype).
- The servers-pane steps at this load.
- Loads above 97.
- Where scroll-at refuses, g g still walks Ups, and that path was not run live at this load with the ring-paced walk (UP_WATCH).
