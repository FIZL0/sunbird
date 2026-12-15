# B121: the servers pane's focus under load

## Question

In B107's run main2 (load 93 to 99), G in the DM list moved no ring. The log said 'cannot focus the servers list first: failed', and 18841 pixels were left. B116 made G pace on the ring, and in 9 runs at load 86 to 100 it did not see this again.

Task: find why focus_list(Servers) fails under load, and retry or fall back. The brief's check: `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check` at load 93 to 99 shows no 'cannot focus the servers list first' in SUNBIRD_LOG over 3 runs, and G passes.

## Reproduction on main (before)

Command: `B121_PROBE=<dir> VIMCORD_CHECK_AREAS=list_hold LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix SUNBIRD_LOG=<scratchpad file> sh scripts/dev-linux.sh vimcord-check`.

The load came from a scratchpad script of busy loops (`timeout 900 sh -c 'while :; do :; done'`). It kept procs_running, read from /proc/stat, near a target. It started when a file the probe touches appeared, and I stopped it by pid.

The probe was a local, uncommitted line in scripts/dev-linux/check-list-hold.sh. I removed it afterwards. It replaced list_hold's steps with:

1. 1, Return (the DMs open).
2. Wait 45 s for the load.
3. Ten rounds of: 1; 2 (vimcord focuses the servers list first, then the DM list); j, Return (a DM opens and the message box takes the focus); 2 again.

So there are 20 picks of the DM list, and each one must focus the servers list first. After that come check_dm_list_start (g g, Return on Friends, 2) and G with its end check, as list_hold does.

For the check runs (chk1 to chk5, see below) the probe was changed to avoid the g g panic (B115): after 2, it wheeled the DM list to its top and clicked Friends (as B116's probe did), waited 90 s for the load (45 s in chk1), then did 8 rounds of 1; 2 (each pick focuses the servers list first), then check_dm_list_start, G and its end check.

The probe skipped two things. The servers-pane holds fail at this load (T30). The g g from the last DM panics Discord (B115).

Runs on main:

- main1 (target 95 runnable, load 78 to 92): 0 failures in 20 picks. g g and Return did not open Friends at the end, so the check failed there and G was not reached. Not a reproduction.
- main2 (target 130 runnable, procs_running 110 to 146, load average 111 to 130): 4 'cannot focus the servers list first: failed' lines in 20 picks. Each came right after 'focus list: the focus did not reach the Servers list in 1.5s'. Discord's main thread stalled during each one: the watchdog logged 'main thread stalled' with stalls of 2.5 to 3.2 s, and frames of 1.27 and 1.41 s.
  - After one of them, the DM list's focus logged 'Channels, section 2 of 4, holds the focus after 0 jumps'. The focus was still in the DM list, so the jump did nothing. The Shift+Tab and Tab after it then moved the focus off the ringed row, so a G after it would move no ring, as in B107's main2 (no G came after this pick in the probe).
  - G itself passed at the end of main2. The failure is rare per G, so the probe repeats the pick to see it.

## Cause

focus_list (crates/runtime-desktop/src/focus.rs) waits 1.5 s (WAIT) for its F6 to reach Phoenix's jump. Under load the main thread stalls for longer than that. The call gives up, and press.rs logs 'cannot focus the servers list first' and goes on to the DM list. The DM list still holds the focus.

A second cause came up on the way. The F6 of the call that gave up reaches the jump later. By then it is older than STALE (1 s), or it is no longer current. So the detour hands it to Phoenix's own jump, which moves the focus one section on.

## What I changed

Files and commits:

- plugins/vimcord/src/press.rs, commit 9ab755c9 ('B121 wip: try the servers list up to 3 times before the channel list's jump'). focus_servers_first() tries focus_list(Servers) up to SERVERS_FIRST_TRIES = 3 times. It retries only while the try fails with Failed: a jump that did not come in time, or no servers list on screen. Any other error will not change, so it stops. Each try logs 'servers list first, try N: failed; trying again' (info) or 'focused the servers list first on try N' (info). Only when all three fail does it log 'cannot focus the servers list first: failed (3 tries)' (warn). Each try first asks where the focus is now.
- crates/runtime-desktop/src/focus.rs, commits abadda62 ('B121 wip: focus-list drops its own late F6s instead of Phoenix's jump moving the focus on'), 17b45f49 (const fn) and c34804f4 (review fixes). This file is outside the brief's listed files. I needed it because retries alone opened the account popout (see below).
  - InFlight keeps when each F6 that focus-list pressed was pressed, until it reaches the jump. It notes each F6 before sending it (so one that reaches the jump at once is known) and takes it back if it could not be sent. Each is forgotten 10 s (OURS_FOR) after its press, longer than the 2.5 to 5 s stalls.
  - An F6 of its own that reaches the jump takes the queued list, whatever its age (take_for). When no current list is queued, the F6 is dropped and logged as 'focus list: dropped a late F6 of its own', instead of going to Phoenix's jump.
  - The user's own F6 still goes to Phoenix's jump. Two limits: which of its F6s never came cannot be told, so one that never came takes the user's F6 only within 10 s of focus-list's last press; and a user's F6 that comes while one of its own is in flight is taken for its own.
- Host tests in focus.rs: each_f6_of_its_own_is_known_once, an_f6_that_never_came_is_forgotten, an_f6_that_never_came_is_forgotten_after_the_last_press, an_f6_that_could_not_be_sent_is_not_in_flight, a_late_f6_of_its_own_takes_the_list_however_old. `cargo test --locked -p phoenix-runtime-desktop focus` passes 11 tests.

The first try (press.rs only) worked for a while in fix1 (see below). Then it failed. From probe 7 on, every focus call failed, including the DM list's. A screenshot showed Discord's account popout open, with the panel at the bottom left. The popout takes every F6. A late F6 had gone to Phoenix's own jump, moved the focus to the account panel, and then the probe's Return opened the panel. Retries add more late F6s, so retrying alone makes this more likely. That is why the focus.rs change was needed.

## Runs with the change (after)

- fix1 (press.rs retries only, target 130 runnable, load 92 to 124): the retries worked at first. The log showed 'focused the servers list first on try 2' and 'on try 3', and then the DM list took 1 jump. From probe 7 on, every focus call failed, as above. The run ended failing on g g: 'vimcord logged no end of the walk in 15 s'.

- fix2 (both changes, before the review fixes; target 130, procs_running up to ~150): retries recovered twice ('servers list first, try 1: failed; trying again' then 'focused the servers list first on try 2'), and 'focus list: dropped a late F6 of its own' followed each timeout: no stray jump, no account popout. No 'cannot focus the servers list first'. The run then panicked Discord in the probe's g g from low in the DM list ('attempted to dereference an ArenaRef after its Arena was cleared'), the known B115 panic, not this change. That is why the probe was changed to start from Friends.
- chk1 (before the review fixes; load 63 to 97): passed. G reached the end (walk ended 4.3 s after the step's wait; wheel moved 0 pixels). No focus failure.
- chk2 (before the review fixes; load 90 to 106): passed (walk 4.8 s, 0 pixels). No 'cannot focus the servers list first'. One 'cannot focus the DiscordList::Servers list: failed' came from pressing 1 itself, which has no retry (filed as B122), followed by 'dropped a late F6 of its own'.
- With the final code (after the review fixes), the brief's check, 3 runs:
  - chk3 (load 84 to 103; picks at 84 to 95): passed. G walk 4.6 s, wheel 0 pixels. No focus failure of any kind.
  - chk4 (load 85 to 98): passed. G walk 2.9 s, wheel 0 pixels. No focus failure.
  - chk5 (load 86 to 105; G at 95 to 99): passed. G walk 4.3 s, wheel 0 pixels. No 'cannot focus the servers list first'. One 'cannot focus the DiscordList::Servers list' from pressing 1 (B122).
  - fix3 (final code, target 130; load 111 to 135, procs_running up to 153): passed, G walk 4.4 s, wheel 0 pixels, no focus failure at all.
- Note honestly: at load 93 to 99 the servers-first timeout did not happen in chk3 to chk5, so these runs show the check passes but do not exercise the retry itself; the retry and the dropped late F6s were seen working in fix1 and fix2 at load 92 to 150.

## Not verified

1. The whole list_hold area at load 85 to 95 (B116 skipped it too). Not run: its servers-pane holds fail at this load (T30) and stop the run, and the g g from the last DM after G panics Discord (B115), so the full area cannot pass at this load whatever this change does. The probe ran list_hold's DM-list part only.
2. The original symptom itself (G moving no ring after a failed servers-first focus) was not caught in a G step on main: main2 showed the failure and the 0-jump DM list focus that leaves the ring off its row, during probe picks, while G at its end passed. The link from that log to B107's 'ring stayed put' is from the code (the Shift+Tab and Tab after a jump that did nothing).
3. The retry at load 93 to 99: no servers-first timeout happened in the three final runs, so it was exercised only at load 92 to 150 (fix1, fix2), and fix2 ran the code before the review fixes (count before send; each F6 forgotten 10 s after its own press).
4. A user's own F6 while vimcord's F6 is in flight, and an F6 that never reaches Discord: host tests only.
5. macOS and Windows: focus-list is Linux only.

## Review

The spec review found, and I fixed: the F6 was counted only after send_code returned, so one reaching the jump first left a count no F6 used up, which could drop the user's F6 for 10 s (now counted before sending, taken back if not sent); one F6 that never came stayed counted as long as presses kept coming (now each is kept with its own press time; the limit left is written above); the retry comment said Failed means only a late jump, but it also means no servers list on screen (comment fixed). It also noted focus.rs is outside the brief's files (kept, see What I changed), that a user's F6 while one of its own is in flight is taken for its own (left, written in the InFlight doc), and that the whole list_hold area was not run (Not verified 1). Follow-up filed: B122, the same retry for pressing 1.

## Privacy

Screenshots were looked at only locally, in the session scratchpad. One, of the account popout, was used to find the stuck state. It shows the person's chats and account. It is deleted. Nothing is committed. Discord's logs stay in the scratchpad. Every run's screenshot folder was deleted after the run. Discord's panic files kept from fix2 were deleted.
