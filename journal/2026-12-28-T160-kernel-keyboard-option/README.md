# T160: a kernel keyboard option for the vimcord checks

Result: works. `VIMCORD_CHECK_KEYBOARD=kernel` works in vimcord-check and in `check-microcord.sh`. The default stays wtype. Any other value is refused.

## Parts

- `kernel-keyboard.py` makes the kernel keyboard (uinput). It takes wtype's arguments over a socket and holds each key down for 70 ms. Before each press it looks whether another program holds the grab. It releases keys when the asker is killed.
- `kernel-keyboard-seat.c` is a preload over `libseat_open_device`. It opens only that node, checks its phys string, grabs it and refuses the rest. It logs each to sway's log.
- `check-lib.sh` has `check_keyboard_start` and `check_keyboard_opened`.
- A stand-in wtype comes first on PATH. The areas that call wtype directly (`check-list-hold.sh`, `check-cursor-walk.sh`) needed no edit.
- A copy of sway sits in the check's folder, because a copy loses cap_sys_nice.
- `.gitignore` lists what git tracks, so it got `scripts/dev-linux/*.c`.

## Fail closed

sway starts with `LIBSEAT_BACKEND=none`, which is no backend. Only the preload sets noop.

Tried by hand with an empty sway:

- A copy without the preload: "No backend matched name 'none'", no device opened.
- The installed sway with the preload ignored: the same message, no device opened.
- A preload with a wrong node: sway aborts, no device opened.

## Results

Run on 2026-12-28, load about 6:

- `mc_first_gg` with the kernel keyboard: PASS.
- `mc_dm_send` with the kernel keyboard, numpad Enter too: PASS.
- `mc_hold` with the kernel keyboard: PASS.
- `mc_first_gg` with wtype, before the edits (baseline): PASS.
- `mc_dm_send` with wtype (the default), after the change: PASS.

Sway's log said `opened and grabbed /dev/input/event259`. It refused 35 other devices. Sway's input devices were only the kernel keyboard. The keyboard is gone after the run.

`kernel-keyboard-test.py` passes:

- No grab: nothing typed.
- Grabbed: the right evdev codes, Shift, text. With an unknown key among the arguments, nothing is typed. A killed asker releases its key.
- Grab gone: nothing typed.

All 23 `scripts/dev-linux/check-*-test.sh` pass.

## Tried and failed

- The first run meant to have the kernel keyboard on ran before the edits were in. The edit command was refused by the safety check. So that run used wtype and became the baseline.

## Not verified

- A real USB keyboard and a person's hands.
- The person's own account and Hyprland as the compositor under test.
- Areas other than the three above with the kernel keyboard. cursor_walk's fast bursts would come about 110 ms apart, past the cursor's 60 ms wait, so they do not test presses inside it; the area now prints a NOTE that says so (added after the runs, only its syntax and the stand-in tests were checked).
- The preload has no committed test, only the trials above and the runs.
- Keypad digits, which need Num Lock. Caps Lock is not supported either.
- Another machine.
- shellcheck is not installed. Only `sh -n` and `bash -n` ran.
- A program such as a key remapper that grabs new keyboards first. The check should then stop, since sway cannot take the grab. This is read from the code, not tried.
