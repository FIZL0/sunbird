# R47: does R26's group-of-40 write move the ring when the known slot is in the group?

## Question

R40 found the channel list ring slot (chain A, page + 0x3fdc) among R26's filtered candidates, so R26's miss is in its
write test. Put the known slot inside a group of 40 small words, write the group with R26's steps (value two rows
down, then Down, Up) and see whether the ring moves.

Result: yes. In a clean start the group of 40 holding the known slot moved the ring, exactly like the slot written
alone. So the group size and the Down-then-Up trigger do detect a real slot. R26's miss is not the group test as a
method. Research only, no product change.

## What I did

- Discord Phoenix signed in on this computer, headless sway, `vimcord-check`, R30's `launcher.py` with `R30_AREA=r47`.
  The probe is `tools/check-r47.sh` with `tools/grp.py`, sourced through a temporary line in
  `scripts/dev-linux/vimcord-check.sh`, reverted afterwards.
- Steps: Escape, Ctrl+Alt+Down twice, `2` (rings the open channel row), Down = p1, snapshot, Down = p2, snapshot, Up = p1.
  Chain A gave the slot at each position. Slot values were u32, p1 and p2 differ (for example 0x10c at p1, 0x103 at p2).
- `grp.py pick` read the two snapshots and took the slot plus 39 other u32 words that are under 65536 at both p1 and
  p2 and differ between them (seeded random pick, from about 5,500 such words in that start, the pick taking at most 2,000 per 16 MB chunk). That mimics R26's
  candidates (small words that change with the row).
- Tests, each from the ring at p1: write the p2 values, press Down, press Up, read the ring (its y) and the slot, then
  write the p1 values back and walk the ring back to p1 by Up and Down until its y matches p1.
  - slot alone
  - group of 40 holding the slot
  - group of 39 without the slot (negative control)

## Findings

Clean start (ring y 234 at p1, 261 at p2), from the run whose log I kept:

| Test | Ring after write, Down, Up | Slot after |
|---|---|---|
| slot alone | y 261 (p2: two rows below the open row, one below where it stood) | p2 value |
| group of 40 with the slot | y 261 (p2) | p2 value |

- Both ended with the ring on p2, the row the written value names: Down went one row on from p2 and Up came back. This
  is R26's setup (ring one row down, value from two rows down) and its expected sign of a real slot: the ring ends
  two rows below the open row instead of one. With no effect it would have returned to y 234. So R26's trigger sees this slot, alone or in a
  group of 40, in one clean start. That is one run, not a rate.
- Group of 39 without the slot: not a clean test, see below.
- Another start (ring y 308 at p1, 335 at p2): slot alone moved the ring to 335 and reset worked. The group of 40 write
  then made Discord exit (the 39 random words are garbage to it in that start). A group write can crash Discord, so a
  test must run it last and restart.
- The ring also moves with the slot written alone in the earlier starts of this task (several runs), always to p2.
- Chain A missed in about half of the 14 starts I made (no page found, the entries led nowhere). This made most runs end
  early: the same flaky miss as R30 described, even with R30's header mask.

## So where is R26's miss?

Probably not the group size and not the Down-then-Up trigger (one clean run each; see Not verified). What is left is R26's candidate set and its values: R26's
snapshots are gone, so I cannot show whether the slot was among its 5,361 small words in R26's start. R40 showed it
was among the filtered candidates in R40's start.

## Not verified

- Group of 39 without the slot, the negative control: after the group of 40 test the ring could not be walked back
  to p1 (the ring stayed at y 261 through 4 tries of Up and Down), so the next test did not start from p1. It proves
  nothing either way. The slot-alone and group-of-40 rows above had clean p1 starts.
- That a group of 40 holding the slot always works: one clean start with a group, another start crashed Discord on
  the group write. Two attempts, not a rate.
- R26's own 5,361-word and 9,799 float-like sets (its snapshots are deleted). My group is 39 random p1-vs-p2 changing
  small words plus the slot, not R26's exact words.
- Windows and macOS. A different server or a folder.
- Why chain A missed in about half the starts: not looked into (R30 covers the header; this is something else, entries led
  to pointer values that were not pages).

## Next ideas

- File: R26's miss then is in what R26's candidates held. Rerun R26's full 5,361-word write test in a start where the
  slot is known (reading chain A first), to see whether the slot is in R26's set, instead of a hand-picked group.
- Chain A's start misses (about half of my starts) hurt every probe and vimcord's own use of it: look at what the seven entries point
  to on a miss.

## Cleanup

- Snapshots deleted. No screenshots kept (grim wrote one file under the check dir, which the check removes).
- The temporary line in `scripts/dev-linux/vimcord-check.sh` was removed; `git diff` of it is empty.

## Also not verified

- After the group of 40 write, the ring could not be walked back to p1, so the group write may leave state behind
  (R26 wrote many groups in a row). Not followed up.
- A crashed Discord on a group write in another start: a group write can itself make a test miss.
- The run log (`check.log`) is not committed; the table is copied from it.
