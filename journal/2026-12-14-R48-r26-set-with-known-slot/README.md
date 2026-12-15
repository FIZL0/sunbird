# R48: is the channel list ring slot in R26's small-word set, and does the write move the ring?

## Question

R47 showed R26's group-of-40 write with Down then Up detects a real slot, so the miss is not the group test. Rerun R26's
small-word write test (words stable per position, different at p0, p1 and p2, back to the p1 value after Up, all three
values under 65536) in a start where chain A names the slot: is the slot in the set, and does writing it move the ring?

The sets here are 639 to 4,933 words, not R26's 5,361: the count depends on the start (R40 saw the same spread), and R26's
exact set is gone. The probe grew between starts: A and B ran an earlier version (A stopped on a script error after the
build, B tested only the slot's full group first, neither logged all ring ys or had the p1/p2 y check), C ran with the
slot-only and slot-less tests but without the y check, D ran the committed script. Chain A named the slot at every
snapshot in all four starts.

Result, in four starts:

- The slot is in R26's small-word set in the three starts where its values at p0, p1 and p2 all differed
  (704, 3,872 and 4,933 words; the slot sat in the first group of 40 or the second).
- In a start where its p1 and p2 values were equal (0xed and 0xed) the slot is not in the set: R26's "different at
  all three positions" rule drops it. That is a way R26 can miss, found by accident in the first start.
- Written alone, the slot moved the ring to p2 in start D (y 493 to 520), the one clean start where the slot alone was
  tested and the ring's p1 and p2 rows differ on screen. Written inside its group of 40, Discord crashed in starts B
  and D, and in start C the ring could not be told apart (see the table). In start C, the one start that ran every group,
  none of the other 96 groups changed the slot's value or the ring's y.

Research only, no product change.

## What I did

- Discord Phoenix signed in on this computer, headless sway, `vimcord-check`, R30's `launcher.py` with `R30_AREA=r48`.
  The probe `tools/check-r48.sh` (sourced through a temporary line in `scripts/dev-linux/vimcord-check.sh`, reverted
  afterwards) and `tools/set26.py` (builds R26's set, writes a group).
- Steps as R40 and R26: Escape, Ctrl+Alt+Down twice, `2`, then eight snapshots (p0a, p0b, Down, p1a, p1b, Down, p2a, p2b,
  Up, p1c, Down, Up, p1d) with chain A read at each (the probe stops if chain A names no page). `set26.py build` keeps
  the R26 candidates whose three values are under 65536 and reports whether the slot is in it.
- Write test: the ring stands at p1; write the group's p2 values, Down, Up, read the ring's y and the slot, write the p1
  values back, reset by Up or Down if the ring's y moved. The slot's group runs first as three tests: the slot alone, the
  group without the slot, the group; then the other groups (run 3 only).

## Findings (one row per start)

| Start | Chain A | p0 / p1 / p2 slot value | Ring y p1 / p2 | Set size | Slot in set | Slot alone | Group of 40 with slot | Other groups |
|---|---|---|---|---|---|---|---|---|
| A | named | 0xbd / 0xed / 0xed | not logged | 639 | no (p1 == p2) | not run | not run | not run (probe stopped) |
| B | named | 0xb7 / 0xd2 / 0xd0 | 409 / 443 | 704 | yes, group 1 of 18 | not run | Discord exited after Down | not run |
| C | named | 0x4f / 0xf8 / 0xf0 | 610 / 610 (list clipped) | 3,872 | yes, group 0 of 97 | ring went to y 576, slot read 0xf0 | ring y stayed 610; slot read 0xf0, not the p1 value 0xf8 | 96 groups: ring y 610 and slot 0xf8 each, no change |
| D | named | 0x8d / 0xec / 0xef | 493 / 520 | 4,933 | yes, group 0 of 124 | ring went to y 520 (p2), reset worked | Discord aborted (core dumped) | not run (crashed); the group without the slot: no change, slot 0xec |

- Start D is the clean one: the ring's rows differ, the slot is in the set, the slot alone moves the ring to p2, the
  group without it does nothing, and the group with it kills Discord. So R26's trigger would see the slot if the
  group with it survived.
- Start C could not tell: p1 and p2 are both at y 610 (the list clips at the bottom), so a ring that went to p2 looks
  unmoved. The slot's value is the better witness: after the group with the slot, Down and Up left the slot at the written
  p2 value (0xf0), while every one of the 96 other groups left it at the p1 value 0xf8. So the group write took effect
  on the slot; only the ring's y could not show it. (Slot alone in C showed y 576 and slot 0xf0: the ring went to the
  open row rather than p2, not understood.)
- A group of 40 holding the slot crashed Discord in B and D and did not in C; the group without the slot never did.
  R47 saw the same once (a group write exited Discord). Which other word does it with the slot written: not found.

## So where is R26's miss?

Not the slot's absence from the set in starts B, C, D. Whether the group trigger sees it was not shown in this run: the
group with the slot never moved the ring where the ring could tell (it crashed Discord), and R47's one clean group run
is the only evidence that it can. Two things remain:

1. Start A's case: if the slot's value at p1 equals its value at p2, R26's
   "different at all three" rule removes it. Start A's value read the same at p1 and p2 (0xed twice), yet in A the ring y
   at p2 was not logged, so I cannot say whether the ring really sat on a third row.
2. A group with the slot made Discord exit or abort in 2 of 3 starts. If R26 met that, it logged "no change" for a
   crash; R26's text does not say. And in a clipped list (start C) the ring's y cannot tell p1 from p2.

Suggest the next test lists the slot's value as the witness, not only the ring's y, and bisects the group that
crashes with the slot.

## Not verified

- R26's own start: its snapshots are gone; this is four new starts, one server. I did not repeat R26's float-like
  9,799-word set.
- Start B: the slot alone and the group without it, because that version put the full group first. Start A: the ring's
  y (an early version did not log it) and the write tests.
- That R26's group-of-40 trigger sees the slot when the group survives: not seen in this run (D crashed, C was clipped).
- Start D: the other 123 groups, because Discord crashed on the slot's group.
- Which word in the slot's group crashes Discord when written with the slot; and why the slot-alone in C went to y 576.
- Whether the p1 == p2 slot value of start A is typical (one start in four).
- Windows and macOS; other servers or folders.
- Start D's check ended with Discord aborted (core dumped) and `exit 1`: expected after the crash.

## Cleanup

- Heap snapshots (about 5 GB per run), `set.txt` and the screenshots in the work dir were deleted. No screenshots kept.
- The temporary line in `scripts/dev-linux/vimcord-check.sh` was removed; `git diff` of that file is empty.
- A run that shared the machine with another agent's vimcord-check waited for its lock (about 6 minutes) and one
  earlier try failed with "debug shell did not answer" while the other check ran; it passed on retry.
