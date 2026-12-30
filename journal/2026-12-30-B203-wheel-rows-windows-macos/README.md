# B203: after a wheel on Windows and macOS, the rows on screen are answered again

## Result

Fixed on Windows (checked in the Windows VM). macOS is checked by type check, host tests and reading its binaries, not run.

Files:

- crates/runtime-desktop/src/gpui_shortcuts.rs: the call and its test. This file is outside the task's file list, because it already hooks GPUI's input dispatcher on Windows and macOS.
- crates/runtime-desktop/src/message_cursor.rs: comments only.
- crates/sigs/src/locate/mouse_input.rs: one constant made public.

## Why B198's check missed it

mc_wheel in check-microcord.sh runs only in the Linux guest. The hook B198 used, the message list's wheel handler, is found on Linux x86-64 only. So the check passed on the one platform with the hook. B198's journal named Windows and macOS as not verified and filed this task.

## Before the fix

main at e17604a3, in the Windows VM. The check FAILS on main. In #tall (30 messages; message 26 has 45 lines, 21 has 80). Steps: wheel down to the newest message, G (does nothing there), k, wheel up N, wait 3 s, L.

Two rounds gave identical results:

- Wheel up 3: drawn-messages answered 26 to 30, but only 26 was on screen. L put the message cursor on 30, with 0 px of its bar showing.
- Wheel up 5: same as wheel up 3, 0 px.
- Wheel up 8: answered 24 to 26, cursor on 25, 48 px. This already passed.
- Wheel up 12: answered 21 to 26, cursor on 25, 48 px. This already passed.

What was on screen was read from the screenshot after wheel up 5 only.

Cause: as in B198 (a). A wheel inside a message taller than the screen brings no other row in. So only that row is drawn again, as a hover does, and the host keeps the old rows. Nothing told message_cursor.rs of the wheel on Windows and macOS.

## Fix

GPUI's input dispatcher is already hooked there for shortcuts, and it sees every input. An input whose tag is the wheel's (the key-down's tag plus 8) now calls message_cursor::wheeled. That draws every row again about 300 and 600 ms later. Linux keeps its own hook. A wheel that turns the picture lens is dropped before this and does not count.

macOS: `sigscan check` finds the dispatcher on 2.0.101652 for arm64 and x86-64. The dispatcher's jump table was read in both. The case 8 past the key-down's copies the 12-byte distance at offset 4, the position at 0x10 and the modifiers at 0x18. That is the wheel's layout the locator reads on Windows (tag 0xF).

## After

Same steps, same VM, only phoenix.dll swapped. The SHA-256 was compared in the VM. Two rounds gave identical results:

- Wheel up 3 and 5: answers 26 alone. L puts the cursor on 26, 604 px. Shots: shots/before-wheel5-L.png and shots/after-wheel5-L.png.
- Wheel up 8: 48 px.
- Wheel up 12: 48 px.

All at least 18 px.

## Tests and builds

- New test a_wheel_is_told_from_the_other_inputs in gpui_shortcuts.rs.
- The 37 message_cursor tests pass.
- cargo check passes for aarch64-apple-darwin and x86_64-apple-darwin with a stand-in C compiler (nothing linked).
- Clippy on Windows and Linux targets shows nothing for the changed file.

## How it was run

A copy of the Windows VM's disk (btrfs reflink) ran in a container of its own, on other ports, so lumen's use of windows-vm and its slot labels could not stop it (T158's trouble). T158's scratch tools were reused. Discord 2.0.101652. Real SendInput wheel and keys.

A scratch vimcord, not committed, holds each plain key with Alt and logs the rows and moves, as in T158. The shipped vimcord holds no keys on Windows. G does nothing there, so the wheel goes down 60 notches instead.

## Trade-offs

- On Windows and macOS any wheel in the window, also over the channel list, causes the two whole redraws. This happens only when a plugin uses drawn-messages or the message cursor.
- A key within about 0.3 to 0.9 s after a wheel can still see old rows, as in B198.

## Tried and failed

- Copying the disk by reflink fails until the target file has the no-copy-on-write attribute.
- Plain cargo check for macOS fails on sunhook-sys's C build, hence the stand-in compiler.
- Nightly rustfmt is not installed, so the format was matched by hand.

## Cleanup

Container, disk copy and Microcord stopped and deleted. windows-vm was never started.

## Not verified

- macOS on a real Mac. This machine has none it may use.
- Windows arm64. The dispatcher has no locator there, so the old behaviour stays.
- A touchpad.
- The shipped vimcord. Its keys are off on Windows and macOS, so today only other plugins that use drawn-messages gain.
- Discord 2.0.101989.
- How the redraws feel on a slow machine.
- Linux's mc_wheel was not rerun. No code built for Linux changed besides a test and a public constant.
