# T147: vimcord's wheel scroll on arm64 Linux

No. vimcord's wheel scroll does not move the DM list on arm64 Linux, neither before nor after a real wheel event. `ui.scroll-at` answers not-on-this-platform both times, at once. `dispatch.rs` (scroll-at) is compiled for x86-64 Linux only, so the platform's default refusal answers. No crash, and no panic in Discord's log of any run (`grep` for "panicked" gives 0). A real wheel scrolls the list normally there.

This corrects F52's journal, which says arm64 scroll-at waits for a wheel as before. Today it refuses always.

![The DM list: after 14 j, after g g before any wheel, after 5 real wheel notches, after g g again](list.png)

## Results

From run 8, the final script, whose picture this is. The first session, driven by hand, and runs 3 and 5 gave the same with the list off its top.

| Step | Result | What was seen |
| --- | --- | --- |
| 14 `j` in the channels pane | Opens DMs | They opened the next row each time, down to Group 30. The list left its top (Friends is out of view), with no wheel event yet. |
| `g g` before any wheel | Does nothing | The list did not move. Log: "cannot scroll the channel list to its Top for its ring: not-on-this-platform". |
| Real wheel, 5 notches down at (225, 500) | Scrolls | The list moved. |
| `g g` after the wheel | Does nothing | The list did not move. Same log line. |

## Focus list is off too

On that build `focus-list` is off: vimcord says "cannot focus the DiscordList::Channels list: not-found-in-this-build". Phoenix logs "focus list: the jump loads no section check, focus-list is off". So `G` and `g g` also stop with "not walking Down/Up: the list has no focus". The walk of Ups that is `g g`'s fallback without the wheel does not run either.

So `G` and `g g` do nothing in the DM list on arm64 Linux. `j` and `k` there do work: they open the next and previous DM with Alt+Down and Alt+Up.

`scroll-list`, `no-page-glide`, `open-media-viewer` and hiding the caret are off as well, as T139 recorded from the locators. Not worth porting: Linux arm64 Phoenix stops at 2498 (T139).

## How it was run

- `scripts/dev-linux/check-arm64-wheel.sh` (new).
- Discord Phoenix 0.1.0.2498 linux-aarch64, the pin, SHA-256 checked.
- Loader cross-built here with cargo-zigbuild for aarch64-unknown-linux-gnu.2.35 (`dev-fast`). vimcord from this branch.
- Debian 13 arm64 (kernel 6.12.122) under qemu-system-aarch64 11.1.3 (TCG, 8 CPUs, 5 GB), headless sway, software drawing.
- Microcord, its TLS proxy and QEMU run in a private user, net, mount and pid namespace with only loopback. QEMU's `restrict=on` plus one `guestfwd` means the guest reaches only the proxy. The script checks the guest cannot reach the internet before Discord starts.
- A disposable Microcord account with 40 extra group DMs.
- Keys by wtype, wheel by virtual-pointer.py. The script compares a checksum of the list's area and fails if the real wheel does not move the list.
- Times: preparing the guest's disk took 15 minutes, once. A run takes about 8 minutes on the busy 16-core machine. Discord starts and signs in within 2 to 3 minutes of that.
- Not installed on this machine: QEMU came from Arch's signed packages (`pacman-key --verify` good), unpacked in the scratchpad (QEMU_ROOT). zig came from the ziglang PyPI package (ZIG).

## Tried and failed

- Run 1 hung at ssh. Inside the user namespace ssh refuses /etc/ssh's config files for their owner, and reads the user's own ~/.ssh/config. Fixed with `-F /dev/null`.
- Run 3 took both answers but did not end until wtype was killed by hand, because the held wtype kept ssh's output open. Fixed by redirecting it. Run 4 ended by itself with exit 0.
- Run 4's before-wheel answer proved nothing by its picture: the slow guest lost half of the 18 `j`, so the list was still at its top, where `g g` cannot move it. The script had taken the moved selection for a scroll. It now presses `j` until a group DM is open and the rows under Friends have moved, and fails if they do not. Run 5 is with that fix.
- The spec review found two ways the script could say "moved" wrongly: a row lit under the pointer, and a list changed by what follows a refused wheel. The pointer now goes there before the picture the wheel is compared with, and a refused wheel is never counted.
- Run 6 had the list at its top again before the wheel: the picture it was compared with was taken before Discord had drawn its window. The script now waits until the list is drawn.
- Run 7 stopped: it waited for one of Group 36 to 40 to be the open DM and saw none in 30 `j`, though vimcord's log says the channel changed. Why was not found, as it kept no picture. The script no longer goes by those names. It prints what each `j` opened, and keeps a picture (lost.png) when it stops. Run 8 is with all this.

## Left as found

- rustup's aarch64-unknown-linux-gnu target was added for the build and removed again.
- The disk images, QEMU and zig were in the scratchpad and deleted.

## Not verified

- Real arm64 hardware. Only emulated. The refusal is compiled in, so hardware cannot change it.
- X11. Only Wayland was tried.
- The script's own download of Debian and Discord. The files were fetched and checked by hand from the same URLs beforehand and put in its folder.
- Running the script with QEMU and zig from PATH, instead of QEMU_ROOT and ZIG.
