# T42: run the check R19 skipped: the slot address, and a screenshot of a hand-written slot change

## Question

R19 (decode RovingState in Discord Phoenix 2.0.100825 so a call can ring a drawn DM row) skipped its check. The check
wants the slot's address and a screenshot of a hand-written slot change that rings a drawn row.

## Result

The check is met by work that landed after R19. It was done in R21 and R24, which followed R19a and R19a1. Nothing new
was written to Discord's memory in this task.

- The slot is one u32 word in the process [heap]. Its offset changes between runs, so each run finds it with its own
  diff. R21 found it at `[heap]+0xe5522c`, and R24 at `[heap]+0xBF58FC`. In R21's run, that was address
  0x561ae75e122c, with [heap] at 0x561ae678c000-0x561ae93f5000. Values are 0x69 to 0x6d for Friends to Quests, then
  0x70, 0x72, 0x74, 0x76 for DM rows 1 to 4. The value 1 means no row is ringed.
  See `../2026-12-10-R21-ring-over-rows/README.md` and `slot-readback.txt` there, and
  `../2026-12-10-R24-ring-over-dm-rows/README.md`.
- Screenshots of a hand-written slot change ringing a drawn row are committed. All chat content is blanked: they show only the ring and the five nav rows (Friends to Quests).
  - `../2026-12-10-R21-ring-over-rows/hand-written-ring.png`: the nav rows.
  - `../2026-12-10-R24-ring-over-dm-rows/dm-row1-hand-written-0x70.png`: DM row 1.
  - `../2026-12-10-R24-ring-over-dm-rows/dm-row3-hand-written-0x74.png`: DM row 3.
  - `../2026-12-10-R24-ring-over-dm-rows/after-j-hand-written-0x74-row-not-composer.png`: after `j`, the write moves
    the ring from the message box to the row.

  I looked at `dm-row3-hand-written-0x74.png` here. It shows the blue ring on the third row under the DM list header,
  below Friends to Quests. That fits R24's text.
- The product now uses this slot. F47a's `ui.ring-row` writes it (`crates/runtime-desktop/src/ring_slot.rs`). It
  finds the slot through a pointer chain, not by a per-run diff.

## What I did

- Read the journals of R19a, R19a1, R21, R24 and T41.
- Ran `VIMCORD_CHECK_AREAS=dm_ring sh scripts/dev-linux.sh vimcord-check` to see whether a live redo is possible
  today. T41 found Discord Phoenix logged out at 00:14 on the same day. The result is under "Live run" below.

## Live run

- The run waited for another slot's vimcord-check to release the lock, then started Discord Phoenix with this branch's
  dev-fast loader.
- Discord Phoenix opened on its login page: "Welcome back!", with the email and password fields and a QR code. The
  account is still logged out, as T41 found. Every step failed (open a channel, `1`, `2`, and 6 `j` opened no DM).
- The banner reads "This build expires in 6 days", so the build expires about 2026-12-20. `ring_slot.rs`'s offsets are
  tied to this build.
- I deleted the screenshots afterwards.

## Not verified

- A fresh live redo of the hand write in this task. The evidence is R21's and R24's runs from 2026-12-10. A redo needs
  Discord Phoenix logged in on this machine, and it is logged out. There is no Discord login in ~/.claude/ACCESS.md.
  A redo would use R21's `tools/launcher.py` and `ctl.py`, and R24's `tools/area.sh.txt`.
