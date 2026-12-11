# T37 message media viewer locator on Windows and macOS: blocked, no Phoenix binaries here

T37 was to run the check skipped in F39a: the "message media viewer" locator
(`media_viewer::message_viewer` in crates/sigs/src/locate/media_viewer.rs) on Discord Phoenix's Windows and
macOS builds. It could not run, because no Windows or macOS Phoenix binary is on this machine or on a
machine it can reach.

## What I did

- `ssh mba` (MacBook Air, arm64) answered this time. Its `/Applications/Discord.app` is the old Electron
  Discord 0.0.424 (`Electron Framework.framework`, Squirrel), not Phoenix. Spotlight (`mdfind`) found no
  `*Phoenix*.app`, there is no `~/Library/Application Support/Sunbird` copy, and `~/Downloads` has no
  Discord dmg.
- The Windows VM (Docker `windows-vm`) and `work` were not searched again. T36 found no Discord there an
  hour earlier, and nothing has installed one since.
- This machine's home folder still has only the Linux build.
- Read the locator. `message_viewer` returns `LINUX_ONLY` for any image that is not ELF
  (media_viewer.rs:347-348). Its "message media viewer" registration in crates/sigs/src/locate.rs (around
  line 1219) returns "Linux only" before calling it. So `sigscan check` on those builds would print
  "Linux only" whatever the binary holds. A real check needs the binaries and a port of the locator to PE
  and Mach-O (x86-64 and arm64), which is new work.

## What I tried that failed

- Nothing failed. `mba` answered but holds no Phoenix.

## Not verified

- The message media viewer locator on Windows and macOS builds, because no Phoenix binary of either is
  here.
