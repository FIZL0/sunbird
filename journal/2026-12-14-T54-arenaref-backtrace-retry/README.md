# T54: next try at catching a backtrace of the ArenaRef panic (F48's skipped check)

## What I did

- Task: catch a backtrace of Discord Phoenix's panic "attempted to dereference an ArenaRef after its Arena was cleared" (after g g in the DM list). F48 saw no panic in 5 list_hold runs and 60 G / g g rounds at load 54-84 (see `../2026-12-11-F48-arenaref-backtrace/README.md`).
- Ran `RUST_BACKTRACE=1 VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check` once on 2026-12-14. It first waited for another slot's check to free the lock. 1-minute load was 28-67 during the run. Exit 1: every step failed. The status bar never moved, no ring moved, and vimcord logged no end of the g g walk. Discord's log says `startup: first screen (login) ... screen=login`, so Discord Phoenix is still logged out on this machine, as T71 found earlier today. No 'panicked' line in the log.
- Deleted the screenshots unopened (the login page shows a QR login code) and deleted the Discord log.

## Findings

- The panic cannot be tried for while Discord Phoenix is logged out: list_hold never reaches the DM list. T41 asks a person to log in (asked 2026-12-14 00:14, not answered).
- T53 has landed: vimcord-check now launches Discord with RUST_BACKTRACE=1 and keeps the log and Discord's module bases when it sees a panic. So any later vimcord-check run that hits the panic keeps its backtrace without a hand run.
- This task is blocked. Reopen it after T41 (the login) lands.

## Not verified

- A backtrace of the ArenaRef panic: Discord Phoenix is logged out, so the DM list and g g in it could not be reached. Only a person can log in (QR code or password).
