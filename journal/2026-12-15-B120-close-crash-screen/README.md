# B120: vimcord-check closes the crash screen its own panic leaves

## Before (main's code)

`SUNBIRD_LOG=<scratch>/before.log LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check`, 2026-12-15 about 02:10 local, while B115 is still open:

- The check failed at 'g g in the DM list: the ring goes to Friends (unchecked)'. Its log has the ArenaRef panic (arena.rs:257).
- **Failing on main:** after the check ended, `pgrep -a -x discord-phoenix` showed `3352415 .../discord-phoenix --ui-crashed`. Its environment had `SUNBIRD_LOG=<scratch>/before.log` (this run's log) and `SUNBIRD_CHECK_DISCORD=1`. The next check would refuse with 'Discord Phoenix is running; close it first'.
- The run never printed "Discord still runs 30 s after it was told to quit", so the cleanup's wait did not run at all. My run's headless sway (`sway -c /tmp/vimcord-check.FIsX3j/config`) and its wtype were also still running, and its temp folder was still there.

I closed the crash screen, the sway and the wtype by their pids. The person allows closing Discord Phoenix for checks.

## Cause

dev-linux.sh runs with `set -eu`, and the EXIT trap's cleanup ran under it. Its first step, `[ -n "$DISCORD_PID" ] && kill "$DISCORD_PID"`, fails when Discord already died in a panic. The failed kill was the last command of an `&&` list, so errexit ended the cleanup there. Nothing after it ran: not the wait for Discord to quit, not closing sway or wtype, not removing the temp folder.

Even with the wait running, it would not have closed the crash screen. It waits on `pgrep -x discord-phoenix` and kills only DISCORD_PID with -KILL, and the crash screen has a new pid.

## Fix (scripts/dev-linux/vimcord-check.sh)

- The cleanup starts with `set +e`, so every step runs.
- New `vimcord_check_close_crash_screens`. For each `discord-phoenix` process whose cmdline has `--ui-crashed` and whose environ has `SUNBIRD_LOG=<this check's log>`, it closes the process by pid. `vimcord_check_await_quit` calls it before its wait loop and on every pass.
- vimcord_check exports `SUNBIRD_LOG="$LOG"`. Without it, a run with the default log would launch Discord with no SUNBIRD_LOG in its environment, and its crash screen could not be matched.

## After

I ran the same command with the fix (`SUNBIRD_LOG=<scratch>/after.log`) at about 02:15 local.

- It panicked at the same step (the ArenaRef panic is in after.log). Then it printed `Closing the crash screen Discord left after its panic (pid 3386117)`.
- **Passing:** right after the check ended, `pgrep -a -x discord-phoenix` printed nothing. No `--ui-crashed` Discord was left with this run's SUNBIRD_LOG.
- No sway was left for this run's temp folder either. The only newer sway, `oA7gPi`, was made at 02:16:11, after my run ended, so it is another slot's next check. That check started instead of refusing.

My first try at the after run refused with "Discord Phoenix is running; close it first". It had waited on another slot's list_hold check, which still ran main's code. That check left its crash screen (pid 3367243, `SUNBIRD_LOG=.../rr1.log`), so this was the bug again, from another slot. I closed that screen by pid and ran again.

## Review fixes

The spec review found two gaps:

- A crash screen that ignores TERM would still be left running.
- A crash screen that starts just as the wait loop ends would be missed.

Now, when the 30 s wait runs out, matched crash screens get `-KILL`. After the loop ends, the check waits 1 s and looks once more.

I tested both offline. The stand-ins were copies of python3 named `discord-phoenix`, run with `--ui-crashed`:

- One stand-in had my log and one had another log. Only mine was closed.
- One stand-in ignored SIGTERM. The plain close left it running, and `-KILL` closed it.

## Not verified

- I did not try a run on the default log, with no SUNBIRD_LOG set. Both live runs set their own log. The new export gives the default log to Discord the same way.
- I did not run the live check again after the review fixes. The offline stand-ins cover the new lines.

- shellcheck is not installed on this machine. I checked the syntax with `sh -n` only.
- I did not run the gate's cargo tests for this script change. `done` runs them.

## Seen, not mine

/tmp still has about 20 headless `sway -c /tmp/vimcord-check.*/config` processes and their wtype keyboards. Earlier panicking checks in other slots left them behind through the same cleanup abort. Some may belong to checks that are running now, so I did not close them. With this fix, new checks no longer leave them.
