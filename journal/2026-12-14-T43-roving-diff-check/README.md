# T43: run the check R19a skipped: a heap diff over 3 ring positions, and a screenshot of a hand-written slot

## Question

R19a (redo R19's RovingState diff from a clean state) skipped its check. The check wants a heap diff over 3 ring
positions and a screenshot of a hand-written slot. R19a had found no state where `j` moves the ring, after two probe
runs and clicks.

## Result

The check is met by later work, R21 and R24, not by a new run here. Nothing was written to Discord's memory in this
task.

- R19a's premise was wrong. `j` never moves the ring over rows. R21 found that Down and Up move it while the ring is
  on a row. After `1`, Return and `2`, the ring is on Friends. `j` opens the next DM and puts the ring on the
  composer (R24 saw it open the third DM). That is the state R19a and R19a1 were stuck in. So R19a's "screenshot after
  each `j`" cannot be met as written; the diff steps the ring with Down instead.
- Heap diff over 3 ring positions: R21 diffed three positions (Friends, Message Requests, Nitro), with two idle
  snapshots each, plus a return to Message Requests. A word is kept if it is stable per position, differs across the
  three, and returns. The run used R21's `tools/launcher.py` (a subreaper, so `/proc/pid/mem` reads and writes work,
  the role R19's `launch.py` was meant to play), `ctl.py` and `diff2.py`. R24 repeated the 3-position diff and got 12
  candidates holding 105, 106 and 107.
- Slot: one u32 in `[heap]`. The offset changes per run. R21 found `[heap]+0xe5522c` (address 0x561ae75e122c in that
  run), and R24 found `[heap]+0xBF58FC`. Values are 0x69 to 0x6d for Friends to Quests, and 0x70, 0x72, 0x74, 0x76 for
  DM rows 1 to 4.
- Hand-written slot screenshots, committed with chat content blanked. They show only the ring and the nav rows:
  - `../2026-12-10-R21-ring-over-rows/hand-written-ring.png`
  - `../2026-12-10-R24-ring-over-dm-rows/dm-row1-hand-written-0x70.png`
  - `../2026-12-10-R24-ring-over-dm-rows/dm-row3-hand-written-0x74.png`
  - `../2026-12-10-R24-ring-over-dm-rows/after-j-hand-written-0x74-row-not-composer.png`
- The product uses this slot. F47a's `ui.ring-row` in `crates/runtime-desktop/src/ring_slot.rs` finds it through a
  pointer chain, not by a per-run diff.

## What I did

- Read the journals of R19a, R21, R24 and T42.
- Ran `VIMCORD_CHECK_AREAS=dm_ring sh scripts/dev-linux.sh vimcord-check` on 2026-12-14 to see whether a live redo is
  possible.

## Live run

- Discord Phoenix opened on its login page: "Welcome back!", with the email and password fields and a QR code. It is
  still logged out, as T41 and T42 found earlier the same day.
- Every step failed. Opening a channel, `1`, `2`, and 6 `j` opened no DM.
- The banner reads "This build expires in 6 days", so the build expires about 2026-12-20.
- I deleted the screenshots afterwards, because the QR code is a login code.

## Not verified

- A fresh live redo of the 3-position diff and the hand write in this task. It needs Discord Phoenix logged in on this
  machine, and it is logged out. `~/.claude/ACCESS.md` has no Discord login.
- The evidence is R21's and R24's runs from 2026-12-10. A redo would use R21's `tools/launcher.py`, `ctl.py` and
  `diff2.py`, and R24's `tools/area.sh.txt`. It would use Down, not `j`, to move the ring.
