# R40: does R26's after-Up filter drop the channel list ring slot?

## Question

R26 kept only words that returned to their first value after Up. If Up at the open row moves the ring, that filter
could have dropped the real channel list ring slot. Rerun R26's snapshots and diff without the after-Up filter, and
see whether the slot address from `ui.ring-row`'s walk (chain A, `ring_slot.rs`, page + 0x3fdc) is among the
candidates.

Result: yes. The known slot is among the candidates, both with and without the after-Up filter. In this run,
R26's after-Up filter did not drop it. Research only, no product change.

## What I did

- Discord Phoenix signed in on this computer, headless sway, `vimcord-check`, with R30's `launcher.py` run with
  `R30_AREA=r40`. The probe area is `tools/check-r40.sh`, sourced through a temporary line in
  `scripts/dev-linux/vimcord-check.sh`, which was reverted afterwards.
- Same positions as R26: p0 = the open row after `2`, p1 = Down, p2 = Down again. Each position was snapped twice
  (a, b). Then Up gave p1c, and Down+Up gave p1d. That is 8 snapshots, about 620 MB each, 74 regions.
- Chain A was read at each snapshot: page 0x55a731229fd0, header 0x4071, slot address 0x55a73122dfac. The address
  was the same at every position.
- Slot values (u32): p0 181 (0xb5), p1 189 (0xbd), p2 174 (0xae), p1c 189, p1d 189. The word before it (the kind)
  was 0x11 at p0 and 3 at p1 and p2. After one more Up from p1 (p0up), the slot read 181 again, so Up returned it to
  the open row's value here.
- `tools/diff40.py` is R26's `diff2.py` with counts and a slot check added. It reports 73 shared ranges, 618,205,184
  bytes, and the slot is in the ranges.
- Candidates are u32 words stable per position (a == b) and different at all three positions:
  - With R26's after-Up filter (p1c == p1a and p1d == p1a): 4,534 candidates, slot among them: yes.
  - Without the after-Up filter: 90,869 candidates, slot among them: yes.
  - Looser (only p1a == p1b stable, different at three positions): 97,128 candidates, slot among them: yes.

## Findings

- R26's after-Up filter did not drop the slot in this run. The slot is among the candidates with and without it.
- The slot's values (181, 189, 174) are under 65536 but are neither rising nor equal-step. In R26 it would fall in
  the "4,618 other words under 65536, any order" group, written in groups of 40 with the invalid pointer nudge
  trigger, and in the later valid re-test of 5,361 small words (groups of 40, Down then Up). R26 saw no change in
  either.
- So the miss in R26 is not the diff filter. It lies in the write test: the groups of 40, the nudge trigger, or the
  kind word. Here p1 and p2 both had kind 3, so a 4-byte id write should have worked, per T47.
- The candidate counts differ from R26's 23,672. With the same after-Up filter this run has 4,534. This is a different
  run with fewer words changed, so I did not compare the counts further.

## Not verified

- T39's case: Up pressed after a write left slot and ring unchanged. This run pressed Up with no write, so it shows
  only that Up brings the slot back on its own. A write before Up was not tried.
- Why this run has 4,534 filtered candidates against R26's 23,672: not looked into.
- The slot's values (181, 189, 174) do not rise with each Down, unlike the row ids (124, 202) in the task text.

- R26's own snapshots no longer exist (deleted), so this is a rerun in a new start, not R26's data. One server, one
  start.
- Whether R26's group-of-40 write test would detect this slot. Not re-run here.
- Windows and macOS.

## Next ideas

- Re-run R26's write test on this run, with the known slot address inside a group of 40. This is a positive control
  for the group test: if the group hides the slot, the group test is the flaw.

## Cleanup

- Snapshots (about 5 GB) were deleted. No screenshots were taken.
- The temporary line in `scripts/dev-linux/vimcord-check.sh` was removed; `git diff` of that file is empty.
- The probe's last step errored with `line 12: $2: unbound variable` after all 8 snapshots were taken. It is harmless:
  the p0up read had no second argument. The `vimcord-check` exit was 1 because of it.
