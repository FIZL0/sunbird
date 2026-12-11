# T36 reaction picker locator on Windows and macOS: blocked, no binaries here

T36 was to run the F38a1a check that was skipped: the "reaction picker" locator
(`reactions::reaction_picker` in crates/sigs/src/locate/reactions.rs) on Discord Phoenix's Windows and
macOS builds. It could not run, because neither binary is on this machine or on a machine it can reach.

## What I did

- Looked for a Windows or macOS Discord Phoenix binary. These places had none:
  - this machine's home folder (`~/Downloads`, `~/Applications`, `~/.local/opt`), which has only the Linux
    `DiscordDevelopment` and a Linux AppImage
  - `rycs` and `tp`, which run Linux
  - `work`, a Windows machine with no Discord folder in `%LOCALAPPDATA%`; a deeper search for
    `Discord*.exe` timed out after 90 s
- `ssh mba` timed out on connect, because the MacBook Air was offline.
- Read the locator. `reaction_picker` returns `LINUX_ONLY` for any image that is not ELF, and its
  registration in crates/sigs/src/locate.rs reports "Linux only" on Windows and macOS. So
  `sigscan check` on those builds would print "Linux only" whatever is in the binary. A real check needs
  the binary, and a port of the locator to PE and Mach-O (x86-64 and arm64), which is new work.

## What I tried that failed

- `ssh mba` failed with `connect to host mbas-macbook-air port 22: Connection timed out`.
- The recursive `Discord*.exe` search on `work` was stopped by its 90 s timeout.

## Not verified

- The reaction picker locator on Windows and macOS builds, because no binary of either is here.
