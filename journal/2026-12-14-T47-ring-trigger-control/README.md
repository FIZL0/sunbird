# T47: positive control for R26's write-then-Down-Up trigger

## Question

R26 (`../2026-12-10-R26-ring-over-channel-rows/README.md`) wrote each candidate word in a server's channel list, then
pressed Down and then Up. It judged a slot real if the ring ended anywhere but one row down. R26 never checked that
this trigger detects a real slot. T47 runs that positive control.

## Result

Not run. Blocked: Discord Phoenix on this machine is logged out. Earlier evidence covers only part of it:

- T39 (`../2026-12-11-T39-ring-row-channel-list/README.md`, 2026-12-11) wrote the real channel list slot through
  `ring_slot::ring_row` (chain A in `crates/runtime-desktop/src/ring_slot.rs`), not through R26's raw poke of one word.
  In run 2, a write of a2 (id 124) with the ring on a0 did not draw the ring on its own for 1.5 s. The next Down put the
  slot at 202 (a3) and the ring on a3's row. So write-then-Down moved the ring from the written row on the real slot.
- That covers the Down half only. R26's trigger adds Up, and T39 once saw Up after a write change neither the slot nor
  the ring, with no explanation. Whether the full write-then-Down-Up trigger, with R26's poke, detects the slot is
  still unchecked. T39 also ran in another session than R26, and R26 does not name its build.

## What I did

- Read the journals of R26, T39, T41 and T46.
- Ran `VIMCORD_CHECK_AREAS=dm_ring sh scripts/dev-linux.sh vimcord-check` on 2026-12-14 to see whether a live control
  is possible. Discord Phoenix opened on its login page ("Welcome back!", email, password, QR code), with the banner
  "This build expires in 6 days". Every step failed, and the check exited 1.
- Deleted the screenshots (the QR code is a login code) and `/tmp/sunbird-vimcord-check.log`.
- Changed no code.

## Not verified

- A live positive control in one run with R26's exact trigger (write, Down, Up) and R26's tools. Discord Phoenix is
  logged out on this machine, and `~/.claude/ACCESS.md` has no Discord login. T41 already asks the person to log in.
- The Up half of the trigger. T39 saw Up do nothing once after a write.
- Other servers, Windows and macOS.

## Next

Once logged in, in one run:

- Read the slot address with `ui.ring-row`'s walk.
- With the ring one row down, write the two-rows-down id at that address with R26's `ctl.py` poke.
- Press Down, then Up, and screenshot where the ring ends (expected: not one row down).
