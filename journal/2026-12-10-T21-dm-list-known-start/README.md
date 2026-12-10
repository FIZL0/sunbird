## Question

Task T21 (vimcord, Vim keys for Discord Phoenix): `list_hold`'s DM list step `G` (`check_dm_list_jumps`, in `scripts/dev-linux/check-list-hold.sh`) failed when the run started with the DM list's last DM already open. A run that stopped after "Return after G" leaves Discord on that DM. The next run's servers-pane Return reopens it. Then `G` moves no ring and its Return opens nothing new.

## What I did

- Added `check_dm_list_start`, called first in `check_dm_list_jumps`. It does:
  - `g g` (unchecked) rings Friends.
  - Return (unchecked title, since Friends is already open when the check's first channel was a server's) opens Friends.
  - Fails if the title still names a DM (starts with `@`).
  - `2` (unchecked) goes back to the channels pane.
- `G` now always walks from Friends at the list's top, so its Return opens the last DM, a new title.
- Runs: `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check`, at load about 50 on 16 cores from the other slots.
  - Servers-pane holds failed in every run for slowness, a known issue.
- Run 1 and run 2 started with a different start: `g g`, Return on Friends, then `check_dm_open`'s `j`s to open the first DM. Both had a temporary stop after "Return after G", to leave the last DM open for the next run. Both failed at "G in the DM list". The ring reached the last DM but went flush at the list's bottom edge, and the wheel then scrolled 26672 px. `check_dm_list_at_end` allows 24 px.
- Run 3 had the same load and no start step (original code, temporary env switch). `G` passed and its Return opened the last DM. The temporary stop then left the last DM open, the state this task describes.
- So the start was changed to Friends with no `j`s. Runs 1 and 2 may be load noise and not the `j`s: R22's journal saw the same `G` failure (26207-26672 px) in 6 of 10 runs at load 50 with the original code. Friends was kept anyway, since it matches the start that passed and needs fewer keys.
- Run 4 started with the last DM open. Discord panicked right after the new unchecked `g g`: "attempted to dereference an ArenaRef after its Arena was cleared" (gpui-pre arena.rs:257). It is the unexplained panic from R22, seen after `g g` at load 40-50. Discord died before Return, so the last DM stayed open.
- Run 5 started with the last DM open, at load 50 falling to 29.
  - The new start steps ran.
  - "G in the DM list" passed (25435 px, the wheel scrolled no further).
  - Return after G opened the last DM.
  - `g g`, Ctrl-d and Return in the DM list passed.
  - The task's check passes.
- The area still failed later. The servers-pane hold `j` got 8 of 12 changes under load. In a server's channel list, `g g`, Ctrl-d and Ctrl-u moved no ring after `G`. That is open task B82, not this one.
- Spec review: the guard only failed on a title starting with `@`, but the last DM is often a group DM, whose title names no `@`. The guard now requires a title starting with `Friends` (as `check-look.sh` matches the Friends page).
- Run 6, with that guard, at load about 26, starting from the server channel run 5 ended on: the whole `list_hold` area passed (exit 0, no FAIL), the new start steps and every DM list step included.
- The temporary stop and the env switch were removed before the commit.
- Screenshots (private chats) were looked at for runs 1-3 and deleted for every run.

## What tried and failed

- Start with `g g`, Return on Friends, then `j`s to the first DM (runs 1 and 2). `G` stopped with the last DM flush at the list's bottom edge, and the wheel still scrolled the list (26672 px).
- Run 4: the unchecked `g g` from the last DM hit the ArenaRef panic before Return. Discord died, so that run gave no result.

## Not verified

- Runs at low load. Other slots kept the load between 26 and 50 all session.
- The `Friends` guard on a run that starts with the last DM open: run 6 started elsewhere. Run 5 (the old `@` guard) did start there and reached Friends.
- Whether the new `g g` from the last DM makes R22's panic likelier. It walks the same long way up that the existing `g g` step does. One panic came in the 3 runs that reached it.
- Whether run 6's first channel was a server's (Friends already open): its servers-pane Return changed the title, which fits, but titles are never printed, so that start is likely but not shown to have run.
