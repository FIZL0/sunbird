# T87: a backtrace of the ArenaRef panic, caught

## What I did

- Task: catch a backtrace of Discord Phoenix's panic "attempted to dereference an ArenaRef after its Arena was cleared" (gpui-pre arena.rs:257:14) after g g in the DM list. T54 and T80 saw none. Since 2026-12-15 it happens on every g g walk (B107's finding, filed as B115, critical).
- T53's kept-panic folder (`~/.local/state/sunbird/vimcord-check-panics`) did not exist. No check run had kept a panic, even though B107 saw 9 panics.
- First run, 2026-12-15 about 01:45 local: `RUST_BACKTRACE=1 VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check`. It waited for another slot's check lock, then refused: "Discord Phoenix is running; close it first". The running Discord was another slot's check Discord, relaunched as a crash screen (`discord-phoenix --ui-crashed`). Its environment had VIMCORD_CHECK_AREAS=list_hold and that slot's SUNBIRD_LOG. Its log had the same panic with a full backtrace. I closed it by its pid. The person allows closing Discord Phoenix for checks.
- Second run: the same command, with LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix, SUNBIRD_LOG, VIMCORD_CHECK_PANICS and VIMCORD_CHECK_SHOTS in my scratchpad. Load was 13 to 15. Every step passed up to "g g in the DM list: the ring goes to Friends (unchecked)", which failed with "vimcord logged no end of the walk in 15 s". Discord's log has the panic at that step, with a RUST_BACKTRACE=full backtrace of 130 frames (0 to 129). Discord relaunched as a crash screen again. I closed it by pid.
- Deleted the screenshot folder unopened.

## Findings

- The backtrace. Frames are bare addresses, because discord-phoenix is stripped. The binary's base comes from frame 128, which is _start's return address: entry 0xa819480, and the call returns to 0xa8194a5. I checked that with objdump.
- `frames.txt` in this folder gives every frame as an offset in discord-phoenix (BuildID d63169eff12bb3b2d558d431230859ba1d5391a4, Discord build 66c23688, release 0.1.0-dev.20261206022811).
- Frames 0 to 11 are the panic machinery and arena code, near 0x17cc0000 to 0x17d19000 (and 0x117fa856, 0xf3e7609). The arena deref is reached through frames 12 to 102, around 0x12b9xxxx to 0x13b4xxxx. That is layout or paint-like recursion, repeating frames such as 0x139fd702 and 0x13939a3f.
- Frame 103 is Sunbird's own `phoenix_runtime_desktop::dispatch::detour` (crates/runtime-desktop/src/dispatch.rs). That is F46's hook on GPUI's Window::dispatch_event for ui.scroll-at. So the panic happens inside an input dispatch that passes through our detour, in Discord's original dispatch. vimcord's g g does not call ui.scroll-at.
- F46 landed 2026-12-14 at 14:39. B98's and T78's runs, later that same day with F46 already in their code, saw no panic. So the detour being on the stack does not by itself show it is the cause: every input dispatch passes through it.
- The other slot's panic (log wheel1) has the same 130 frames and the same offsets (compared with the same offset script on both logs; the logs themselves stay out of the repo). It is the same path both times. The base line at the top of `frames.txt` is that run's load address, of no use without its log.
- Two check bugs, filed as follow-ups (ids below):
  - The walk step's 15 s timeout does not look for a panic. So the check reports "no end of the walk" instead of the panic, and T53's keep never runs: no kept log, no maps.
  - The crash screen Discord relaunches after a panic is left running. So the next check refuses to start.

## Follow-ups

- B119: the walk step checks for a panic before it reports "no end of the walk" (check-list-hold.sh).
- B120: the check closes the `--ui-crashed` screen that its own panic leaves behind (vimcord-check.sh).
- B115 (open, critical): this backtrace was added to it as a note.

## Not verified

- Which of detour's two calls of `original` frame 103 is: the queued synthetic scroll, or the real event. The release libphoenix.so is stripped and the maps were not kept, so libphoenix's base is unknown.
- Whether removing the detour stops the panic. That is B115's work, not this task's.
- Symbol names inside discord-phoenix (stripped).
- X11, macOS, Windows.

## Privacy

- The screenshot folder was deleted unopened. The Discord logs stay in the scratchpad only, not committed.
