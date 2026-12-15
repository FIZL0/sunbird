# R51: which word in the slot's group of 40 crashes Discord, and does the group move the ring when it survives?

## Question

R48: written inside R26's group of 40, the channel list ring slot made Discord exit or abort in 2 of 3 starts; the group
without the slot never did. Bisect the group, reading the slot's value after Down, Up as the witness, and check what R48
skipped: R26's group of 40 moving the ring when the group survives.

Research only, no product change.

## Result

1. **No single word was found.** The crash is not tied to a word or a half of the group:
   - Start 2: slot plus group words 30..38 crashed Discord (gpui panic `window.rs:4784 range end index`), after slot
     alone, 0..19, 20..38, 0..9, 10..19 and 20..29 each survived.
   - Start 3: the very same subset (30..38) and every smaller piece (30..34, 35..38, 30..32, 33..34, 35..36, 37..38) survived,
     with the slot alone: 8 slot writes, no crash.
   - Start 4: the full group of 39 words plus the slot survived three times, then crashed (SIGILL) at the end of the
     fourth write (during the restore after the test's result was read).
   Positions are by address order within the slot's group, and the group's membership differs per start, so a position
   does not name the same word between starts: start 2 and 3 wrote different words under the label 30..38, so they do not
   show that the crash is random. What they show is that no half or quarter of the group crashed twice, and the bisect
   could not narrow it. The crashes came at the 7th and 5th write cycle with the slot (R48: the 1st); the slot written
   alone never crashed (3 of 3 starts here; R48's start D alone also survived). Start 5 crashed without the slot (see 5), so
   the slot is not shown to be needed.
2. **R26's group of 40 does move the ring when the group survives** (the check R48 skipped), shown by start 4 only: the
   full group of 40 (slot at its p2 value) three times, Down, Up: the ring went to the p2 row (y 373 to 407, rows distinct),
   the slot read its written p2 value, and the ring went back after the restore and a reset. In start 3 the slot alone and
   subsets of at most 9 other words did the same (y 307 to 354). So R26's trigger sees the slot when its group survives;
   R26's miss is not that.
3. The slot's value read after Down, Up always equalled the value just written, so it only shows the write held, not
   that the ring moved; the ring's y is what shows the move (in start 5 the slot read 0xa, a value nobody wrote, beside a
   ring the finder lost). Read both.
4. Start 1: the slot's p1 and p2 values were equal (0xd7 twice) and the ring's y did not change either (347 at p1 and p2).
   The slot was not in R26's set ("different at all three"), and here the ring really stayed on one row. Together with
   R48's start A, that is two of the nine starts of R48 (A to D) and R51 (1 to 5) where R26's rule drops the slot.
5. Start 5 (plan: slot alone, then the group without the slot six times, then the group with the slot): after the slot
   alone the ring vanished from the screenshots (ring finder found nothing) and the slot read 0xa, a value neither p1
   nor p2 (0xc9 and 0x36); Discord exited after Down in the third group-without-slot test. This contradicts R48's "the group
   without the slot never crashed", but the state was already odd, so I count it as one unclear crash, not a clean control.

So the two ways R26 can miss are: the slot's value is equal at p1 and p2 (the set drops it), and a crash of Discord in the
group's write (which R26 may have logged as "no change"). Next idea: a count control (the slot alone written 20 times,
then the group without the slot 20 times, in one start) to tell a crash per write count from a crash per word.

## What I did

- As R48: Discord Phoenix signed in on this computer, headless sway, `vimcord-check`, R30's `launcher.py` with
  `R30_AREA=r51`; the probe `tools/check-r51.sh` (sourced through a temporary line in `scripts/dev-linux/vimcord-check.sh`,
  reverted afterwards) and `tools/set51.py` (R48's `set26.py` plus `sub:LO:HI` and `nos:LO:HI` modes).
- Eight snapshots, chain A read at each, R26's small-word set built, then tests: write new values (slot alone, or slot
  plus group words by position), Down, Up, read ring y and slot, write old values back, Down, Up, reset the ring to the
  p1 row. Start 2 ran without the ring reset (added after it); starts 3 to 5 with it.
- Five starts: 1 (no slot in set), 2 (crash on 30..38), 3 (all survived), 4 (full group three times, then crash),
  5 (odd).

## Not verified

- Which word makes the group crash: not found; the crash did not repeat on the same subset (start 2 vs 3).
- Whether the crash depends on the number of writes in a start: crashes at the 5th and 7th write cycle (start 2, 4) are a
  guess, not tested with a count control (slot alone 20 times).
- Logs were not kept (they may hold window titles), so the y values and crash points above cannot be rechecked.
- R26's own start and its 9,799-word set: gone; the sets here were 1,785 to 14,098 words.
- The group without the slot as a clean control: start 5 mixed it with a broken ring state.
- Why start 5's slot read 0xa after the slot-alone write, and why the ring vanished.
- Windows and macOS; other servers or folders.

## Cleanup

- Heap snapshots, the set file and screenshots in the work dirs were deleted; logs were not kept (they may hold window
  titles). The temporary line in `scripts/dev-linux/vimcord-check.sh` was removed; its `git diff` is empty.
