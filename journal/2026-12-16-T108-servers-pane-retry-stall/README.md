# T108: pressing 1 recovers from a real focus timeout

## Task

B122 made pressing 1 (the servers pane) try to focus the servers list up to 3 times. Its check skipped one thing. In its 3 probe runs at load 92 to 153, the focus never timed out, so the retry never ran. T108 runs that check: a press of 1 where the first focus try times out, and the retry recovers.

## Approach

Waiting for load alone to cause a timeout is slow and random. B121 needed load 110 to 146 and 20 picks to see 4. So the probe tries to make the stall happen on purpose.

The first idea failed (run1). It pinned Discord's main thread to one CPU beside 48 busy loops, and pressed 1 in 8 rounds. Every round focused the servers list on the first try ("Servers, section 1 of 5, holds the focus after 1 jumps"). The watchdog logged two main-thread stalls (6.3 s and 3.4 s), but neither came during a focus. The main thread sleeps between events, and the scheduler runs a woken thread soon, so a short focus jump still fits. CPU share alone does not stall it.

The probe used instead freezes the focus jump itself:

1. Press 2 (the channels pane).
2. Press 1 with wtype.
3. Wait a delay (by round, cycling through 0, 0.02, 0.04, 0.06, 0.08 and 0.1 s), then send SIGSTOP to Discord's process, wait 2.5 s, and send SIGCONT.

The stop freezes the focus jump mid-way. The first try's 1.5 s wait runs out, and its F6 reaches the jump late. This is the same case B121 saw at load 92 to 150.

Limit: SIGSTOP also stops the plugins' thread. Under real load only the main thread stalls. The first try's wait still times out, because the clock runs on during the stop.

The probe is a scratchpad wrapper. It sources the vimcord-check scripts and adds one area, stall1. Nothing in the repo changed for it. Command shape: `ROUNDS=12 [LOAD_LOOPS=100] PROBE_OUT=<file> VIMCORD_CHECK_AREAS=stall1 LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix SUNBIRD_LOG=<file> sh <scratchpad>/stall1.sh`.

## Result

Check passes. The retry on pressing 1 recovers from a real focus timeout.

- run2 (no extra load, 12 rounds): 8 rounds had try 1 time out ("focus list: the focus did not reach the Servers list in 1.5s", then "[vimcord] servers pane, try 1: failed; trying again"). All 8 logged "servers pane: focused the servers list on try 2". 4 rounds (stops at 0.08 and 0.1 s) focused before the stop, with no failed try. Late F6s were dropped ("focus list: dropped a late F6 of its own") or taken by try 2.
- run3 (100 busy loops, load 71 to 96, 12 rounds): 9 rounds had try 1 time out, and all 9 recovered on try 2. 3 rounds focused on try 1. The watchdog logged main-thread stalls of 2.9 s and 3.0 s during rounds 2 and 11.
- Over both runs: 17 timeouts, 17 recoveries on try 2. No "cannot focus the DiscordList::Servers list" and no panic. vimcord-check passed each run, and Discord was alive after every round.
- Privacy: screenshot folders from all three runs were deleted. Logs are kept only in the session scratchpad. Nothing was committed.

## Tried and failed

- run1, the first idea: pin Discord's main thread beside 48 busy loops and press 1. Every round focused on the first try, so the retry never ran. See Approach.

## Not verified

1. A stall from load alone that lands during a press of 1. Load 71 to 96 plus loops did not cause one by itself here. The timeouts came from the SIGSTOP. The recovery path is the same code either way.
2. All 3 tries failing (a stall over about 4.5 s). Not forced. Then press() logs "cannot focus the DiscordList::Servers list: failed", as before B122.
3. macOS and Windows. focus-list is Linux only.
