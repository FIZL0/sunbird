# T47: positive control for R26's write-then-Down-Up trigger

## Question

R26 (`../2026-12-10-R26-ring-over-channel-rows/README.md`) wrote each candidate word in a server's channel list, then
pressed Down and then Up. It judged a slot real if the ring ended anywhere but one row down. R26 never checked that
this trigger detects a real slot. T47 runs that positive control.

## Result

Met by earlier live evidence. The live redo is blocked: Discord Phoenix on this machine is logged out.

- T39 (`../2026-12-11-T39-ring-row-channel-list/README.md`, 2026-12-11, the same Linux discord-phoenix build) is a
  positive control on a server's channel list with the real slot (chain A in `crates/runtime-desktop/src/ring_slot.rs`).
  In run 2, a write of a2 (id 124) with the ring on a0 did not draw the ring on its own for 1.5 s. The next Down put the
  slot at 202 (a3) and the ring on a3's row. So write-then-Down moves the ring from the written row on a real slot.
- Why that covers the Down-Up trigger: R26 wrote the two-rows-down value with the ring one row down. With a real slot,
  Down moves the ring to three rows down. Up then gives either two rows down, or, if Up does nothing (T39 saw Up change
  neither the slot nor the ring once after a write), three rows down. Without a slot the ring ends one row down. Both
  real-slot outcomes differ from that, so the trigger detects a real slot as long as Down works after a write. T39
  showed that it does.
- Consequence for R26: the trigger was sound, so R26's miss more likely comes from its filter. T39 found that the
  channel list's slot holds row ids like 124 and 202, which are under 65536 and so in R26's small-word range. R26's
  diff kept only words that went back to their first value after Up. Given T39's Up anomaly, or Up behaviour at the
  open row that R26 did not record, that filter may have dropped the real slot. This is a hypothesis, not checked.

## What I did

- Read the journals of R26, T39, T41 and T46.
- Ran `VIMCORD_CHECK_AREAS=dm_ring sh scripts/dev-linux.sh vimcord-check` on 2026-12-14 to see whether a live control
  is possible. Discord Phoenix opened on its login page ("Welcome back!", email, password, QR code), with the banner
  "This build expires in 6 days". Every step failed, and the check exited 1.
- Deleted the screenshots (the QR code is a login code) and `/tmp/sunbird-vimcord-check.log`.
- Changed no code.

## Not verified

- A live positive control in one run with R26's exact trigger (write, Down, Up) and R26's tools. Discord Phoenix is
  logged out on this machine, and `~/.claude/ACCESS.md` has no Discord login. T41 and T46 already ask the person to
  log in.
- The Up half of the trigger on its own. T39 saw Up do nothing once after a write. The argument above does not need it.
- Whether R26's after-Up filter dropped the real slot.
- Other servers, Windows and macOS.

## Next

Once logged in, in one run:

- Read the slot address with `ui.ring-row`'s walk.
- Write the two-rows-down id with the ring one row down.
- Press Down, then Up, and screenshot where the ring ends.
- Rerun R26's diff without the after-Up filter, and check that the known slot address is among the candidates.
