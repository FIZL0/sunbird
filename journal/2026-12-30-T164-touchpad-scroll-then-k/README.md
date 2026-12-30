# T164: k after a two-finger scroll up on a touchpad

## Result

The check B193 skipped passes on Linux against Microcord with a simulated touchpad: 10 of 10 scrolls, 0 left the message cursor on a hidden message. No product code changed. Command: `scripts/dev-linux/check-microcord.sh mc_touchpad`.

Each row is one kind of swipe. The first pair of numbers is for the `k` 3 s after the swipes, the second for the `k` 1 s after: messages up, then pixels of the message cursor's bar that show. 18 px is the least that passes.

| Swipe | k 3 s after: messages up, bar px | k 1 s after: messages up, bar px |
|---|---|---|
| 50 mm in 1000 ms | 26, 48 | 61, 41 (this one began 36 messages up, see the G finding) |
| 50 mm in 300 ms | 41, 48 | 40, 48 |
| 50 mm in 120 ms | 72, 48 | 72, 48 |
| 3 swipes of 40 mm in 250 ms | 85, 48 | 84, 35 |
| 4 swipes of 50 mm in 120 ms | 145, 48 | 145, 48 |

Screenshots of the first and the sixth try were looked at. In both, `k`'s message is highlighted at the bottom of the screen. In the sixth it is partly under Discord's "You're Viewing Older Messages" bar.

## How

A uinput touchpad with two real contacts, read through the kernel, libinput and sway's own touchpad scrolling. A virtual pointer only put the pointer over the messages. sway listed exactly one keyboard and one touchpad.

## Found on the way

After the four fast swipes (145 up), Discord had dropped the newest messages, and the next `G` stopped at the newest one still loaded: `G k k` ended on Long 114 of 150, with "You're Viewing Older Messages" and "Jump To Present" showing. plugins/vimcord/README.md says G goes to the newest message. Seen once, in the one try of the run that pressed G after such a scroll, with more tries following. Filed as B398.

Tried and failed: the first touchpad was taken by udev for a pointing stick, because EV_ABS was not set, so the check stopped before Discord started.

The kernel keyboard's code was split to share it with the touchpad, so it was run alone too: `VIMCORD_CHECK_KEYBOARD=kernel scripts/dev-linux/check-microcord.sh mc_first_gg` PASS, with sway opening the keyboard only. kernel-keyboard-test.py and kernel-touchpad-test.py pass.

## Not verified

- A physical laptop touchpad. This one is simulated, so its feel, palm detection and vendor quirks are untested.
- Windows and macOS.
- The person's own account.
- Hyprland. The check's compositor is sway.
- That Discord was told the scroll's source is a finger. This was inferred from libinput and sway, not read from the Wayland traffic.
- That mc_touchpad fails on the code before B193. That was not tried.
