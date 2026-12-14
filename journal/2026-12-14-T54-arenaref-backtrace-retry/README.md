# T54: next try at catching a backtrace of the ArenaRef panic (F48's skipped check)

## What I did

- Task: catch a backtrace of Discord Phoenix's panic "attempted to dereference an ArenaRef after its Arena was cleared" (after g g in the DM list). F48 saw no panic in 5 list_hold runs and 60 G / g g rounds at load 54-84 (see `../2026-12-11-F48-arenaref-backtrace/README.md`).
- Ran `RUST_BACKTRACE=1 VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check` once on 2026-12-14. It first waited for another slot's check to free the lock. 1-minute load was 28-67 during the run. Exit 1: every step failed. The status bar never moved, no ring moved, and vimcord logged no end of the g g walk. Discord's log says `startup: first screen (login) ... screen=login`, so Discord Phoenix is still logged out on this machine, as T71 found earlier today. No 'panicked' line in the log.
- Deleted the screenshots unopened (the login page shows a QR login code) and deleted the Discord log.
- Second session, 2026-12-14 afternoon. T41 had landed, so Discord Phoenix was signed in.
  - Run 1: `RUST_BACKTRACE=1 VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check`, Discord signed in. It passed, every step. Load was 33 at the start and fell to 7 when other slots went idle. It reached "g g in the DM list: the ring goes to Friends" from the last DM; the walk ended 10.7 s after the step's wait. No 'panicked' line in the log.
  - Runs 2-5, a batch run beside 40 busy loops of mine (timeout'd `sh -c 'while :; do :; done'`, pids kept and killed after). 1-minute load was 42 at the start, then 72-94 for the rest.
    - Runs 2 and 3 reached g g in the DM list from the last DM (walks ended 7.3 s and 8.0 s after the step's wait), and the server channel list G / g g. No panic. Both failed only the servers pane j/k holds: the ring was slow under load (too few changes while held, or still changing 1.3 s after release). That is slowness, not this panic.
    - Runs 4 and 5 waited for another slot's check to free the lock, then failed at the start: "The debug shell did not answer in 60 s" and "vimcord is not on", at load ~93. They never reached the DM list. No panic.
  - No 'panicked' line appeared in any run's Discord log. The T53 panic folder (`~/.local/state/sunbird/vimcord-check-panics`) was never created.
  - Deleted the screenshot folders of my runs unopened.

## Findings

- With Discord signed in, 3 runs reached the risky g g from the last DM: run 1 at load 33, runs 2 and 3 at load 72-94. None panicked. Added to F48's 2 runs (of 5) that reached it and its 60 rounds at load 54-84, and R22's 0 of 4 before B85, the panic looks gone since B85's paced walk. Its cause inside Discord is still unknown.
- Runs 4 and 5 never reached the DM list (the debug shell did not answer at load ~93), so they add nothing to that count.
- T53 has landed: vimcord-check launches Discord with RUST_BACKTRACE=1 and keeps the log and Discord's module bases when it sees a panic. So any future panic in any check run keeps its backtrace without a hand run.
- Stopping here: more runs are unlikely to catch it.

## Not verified

- A backtrace of the ArenaRef panic: it did not happen in any run, so there was nothing to catch.
- Loads above 94.
- X11, macOS, Windows.
- Whether a real held Up key without vimcord panics.
