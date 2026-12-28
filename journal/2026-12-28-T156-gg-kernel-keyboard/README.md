# T156: g g and the ring with a kernel keyboard

Result: PASS. The check that B107 skipped, on a busy computer (2, G, then g g in the DM list; ring on Friends, list at its top), passes with a virtual kernel keyboard (uinput) standing in for a physical one. No code changed.

## Results

| Run | Load (1 min) | Rounds (walk times) | Result |
|-----|--------------|---------------------|--------|
| Idle, first | 5.8 to 10.5 | 3 (2655, 2001, 2001 ms) | PASS |
| Loaded | 87.1 to 92.2 | 3 (2843, 2004, 2009 ms) | PASS |

In every loaded round: G ringed the last DM (list at its bottom, within 16 px of padding). g g ringed Friends. The wheel then moved the list 0 px (it was at its top). Return opened Friends. Every key press lasted 70 to 71 ms. No panic.

shots/load-gg-round3.png is after g g in loaded round 3.

## Log

vimcord's log said, for each loaded round:

    walked Up by the wheel in 2843 / 2004 / 2009 ms: the ring is on the first row

## How it was run

- Run on 2026-12-28, 16 cores. Discord Phoenix on Microcord, a disposable account with 40 group DMs added. 3 rounds per run, each run in one Discord session.
- The idle run came first, then the loaded run. Busy loops started after Discord was up and the DMs were open, and held the load.
- A uinput keyboard with US evdev codes, 70 ms presses.
- The check's headless sway ran with WLR_BACKENDS=headless,libinput and libseat's noop backend. A small preload over libseat_open_device refused every device but that keyboard and grabbed it (EVIOCGRAB), so its keys could not reach the desktop. The keyboard program refused to type unless something held the grab.
- Stand-ins for wtype and sway, first on PATH, let check-microcord.sh and the check's own steps run otherwise unchanged. No wtype virtual keyboard existed. The pieces were in the session's scratch folder, not committed.

## Tried and failed

- /usr/bin/sway has the cap_sys_nice file capability, so LD_PRELOAD was ignored in the first trial (an empty sway with wev, no Discord). For about 10 s that sway opened the desktop's real input devices, read-only and with no grab. Its key log was deleted unread.
- Fix: a copy of sway without the capability, and the noop backend switched on only by the preload itself. Without the preload, no device opens.

## Not verified

- A real USB keyboard and a person's hands. The kernel path from evdev on is the same; the USB part and human timing are not.
- The person's own account and Hyprland. The check ran in headless sway on Microcord.
- Loads above 92.
- B107's original failure was not seen here either. This shows g g works now, not what fixed it.
