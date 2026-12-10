# R19a: redo the RovingState diff from a clean state

## Question

Can the RovingState diff of R19 be redone from a clean state, where keys alone make the DM list ring move on each `j`,
so that the diff can name the active slot of leyline `RovingState` in Discord Phoenix 2.0.100825?
Check wanted: the ring moves per `j` (screenshot), then a heap diff with R19's `launch.py`, then a hand-written slot
change with a screenshot of the ringed drawn row.

Result: not met. The task ends partial. No slot address, no heap diff, no hand-written slot. The product is unchanged.

## What I did

- Applied R17a's `probe-check-list-hold.patch` temporarily, trimmed so the probe stops after key `2` and waits. Reverted
  it afterwards.
- Ran the probe under R19's `launch.py`, with a copy whose scratchpad path was changed. `VIMCORD_CHECK_WAIT=1500` was
  set because another vimcord-check held the lock for about 10 minutes.
- Two probe runs. Keys were pressed with `wtype`, and a screenshot with `grim` was taken after each key. Clicks used
  `scripts/dev-linux/virtual-pointer.py`.

## Findings

- Discord restores the last open DM on start. At the start of each run the window title was already `@<dm>`, one DM
  was open, and the composer held drafts typed by R19's runs.
- After keys `1`, Return, `2`, the screenshot showed pane [2] (channels) active and the open DM row ringed in blue. That
  is the B79 state.
- The first `j` did not move the ring. Escape did not either. The `j` moved vimcord's pane to [3] (messages), and the
  ring stayed on the open row.
- The following `j`, `2`, `k`, and Down were typed into the message composer. The composer showed `jjj2jj2` and `j2j2k`,
  with no focus ring on the list first.
- Clicking a DM row opens that DM and focuses the composer. Clicking elsewhere, Escape, and `2` did not return focus to
  the list.
- In NORMAL mode, Ctrl+a selects the page text, and BackSpace is swallowed. Clearing a draft needs `i` first.
- So keys alone did not reach a ring-moving state while a DM is restored. Inferred, not tested here: R17a got one
  because no DM was open, so the first `j` opened the first DM.
- Clicks (virtual pointer) were used to try to recover the state, against the task's keys-only rule; they did not help.
- Because the ring never moved, no heap diff was run. Any diff would have recorded composer typing, as in R19.

## Not verified

- Everything about RovingState: no slot, no diff, no hand-written slot change, no screenshot of a drawn row ringed by a
  hand change. No state where `j` moves the ring was reached.
- Whether `/proc/pid/mem` writes change live GPUI state. Still untested.

## Cleanup

- The drafts left in two DM composers by my keys were cleared by hand.
- The temporary patch was reverted.
- The screenshot directories of this run were deleted. No screenshots are committed, since they show private chats.

## Follow-up

R19a1 is filed:

- Start from a state with no restored DM. Try clicking Home first, or use a data dir whose last channel is not a DM.
- Check why the first `j` after `2` leaves the pane when the rung row is the open DM. This may be a vimcord bug worth its
  own B task.
