# T148: the honeypot guard took the fixture's channels for unreadable

2026-12-28, on branch task/T148.

## Result

The honeypot guard answered "could not be read" for the fixture's channels, so vimcord-check's steps took them for honeypots. The cause is in storeGuilds in scripts/dev-linux/check-lib.sh, not in Microcord or phoenix.discord.get.

## Cause

storeGuilds lists the channels from Discord's cache and kept only those whose last field in channel_access is true, taken for "the account can see it". That field says whether the channel has permission overwrites of its own. The fixture's channels have none, so storeGuilds listed no channels, the guard did not find the open one, and answered "unknown", said as "could not be read".

## How known

The guest's cache held `[hash, 84992, null, 0, false]` for each fixture channel. 84992 has View Channel (1 << 10). Counts only (no names or ids) read, read-only, from this machine's own Discord cache, over about 6,600 channels: the last field is true exactly where the channel has overwrites; many of those lack View Channel.

## So on real accounts too

A channel without overwrites was taken for a honeypot: safe, but the check moved on for nothing. The pickers of channels to open (check_honeypot_pick, check_big_pick) could choose one the account cannot see.

## The change

- storeGuilds reads the View Channel bit in channel_access' second field; a category stays listed when a channel in it can be seen. The change is in check-lib.sh (not on the task's file list, but it holds the fault). check-honeypot.sh needed no change.
- vimcord-steps.sh lost its override of check_honeypot_open. Its start area now fails when the guard cannot read the fixture's #general.

## Check

- New offline test scripts/dev-linux/check-store-test.sh runs storeGuilds' own SQL and JavaScript in node on a small SQLite database. It fails on the old code (lists hidden channels, leaves out plain ones) and passes now.
- check-big-pick-test, check-honeypot-test, check-long-first-test and check-look-server-test pass.
- scripts/dev-linux/check-microcord.sh mc_look with the override removed: PASS, the start area says "the honeypot guard read #general: no honeypot".
- The other areas that used the override, same way: mc_dm_send, mc_click_open and mc_first_gg PASS.

## Not verified

- vimcord-check on the person's own account with the new list (not run; only the counts above).
- Whether Discord draws a category the account cannot see but has a visible channel in (assumed yes, from its web client).
