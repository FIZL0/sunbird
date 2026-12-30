# T166: #general did not open by its link, cause not found

## Result

Partial. The task waits for a Microcord check run in which #general does not open by its link, so the link command's log and Discord's state can be read. That failure did not come back, so the cause is not found and nothing is fixed. No kept run after T162 had it either.

File changed: scripts/microcord/vimcord-steps.sh (check_open_channel). When #general does not open, it still fails, then moves the mouse and 2 s later says whether the title changed. It also reads the link command's exit again. "it opened once the mouse moved" means Discord had the link and the mouse, or the screenshot taken just before it, woke it (or the link was over 11 s late). "nor did it open" means Discord did not get the link (yet, if the command still runs), or a mouse move does not wake it. With no pointer it gives no verdict. The move may wake Discord, so the areas after it may pass where they failed before; the run as a whole still fails. This is only there and not in mc_open, since mc_react opens a place that is already open.

## Runs

All with `MICROCORD_LAG_MS=50 taskset -c 0,1`, busy loops on cores 0,1, and mc_click_open.

- Current code, 12 loops, 8 runs: #general opened in 8 of 8. Discord fully loaded at 25 to 34 s.
- B204's own commit d0d3af4d (which failed 3 of 3 starts slower than 100 s on 2026-12-28) with T162's mc_open put in, 40 loops, 6 runs: runs 1, 2, 3, 5 and 6 opened #general, fully loaded at 41 to 60 s. Run 4 stopped before the link because Discord came up signed out (the OS keychain did not answer under load).

The second set does not clear the old code. None of its runs was as slow as B204's failures (107 to 112 s), and T162 had starts up to 142 s on newer code with no failure.

## Compared

- The Linux runtime code did not change between d0d3af4d and now (the crates diff is Windows/macOS wheel code, comments and a test), so a code fix in the runtime does not explain why it stopped. The vimcord plugin did change (its message cursor keys), which was not ruled out.
- The failed run's Discord log (~/.cache/sunbird/microcord-check.rX3FcZ) has no kind of line that passing runs lack.
- No system packages were upgraded in that time per pacman.log (grep found none). The machine was rebooted on 2026-12-28 at 16:19, after the failures (14:07 and that afternoon). This is a coincidence worth knowing, not a proved cause.

## Change tests

Both messages were tried with a temporary sleep before the link command (12.5 s, then 60 s; removed after, file compared equal). Each printed its message and the check failed as it should. Then the final code without the delay, no load: mc_click_open passed.

## Not verified

- The cause.
- The new lines on a real failure.
- Whether a mouse move wakes Discord in that state (the failed run woke on a click).
- B204's code at a start slower than 100 s.
- shellcheck (not installed here); only `sh -n` was run.

## Next

At the next failure, read the three lines together: the link command's exit, Discord's state, and what the mouse move did.

## Left behind

~/.cache/sunbird/microcord-check.t166-* (disposable accounts only).
