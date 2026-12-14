# T47: positive control for R26's write-then-Down-Up trigger

## Question

R26 (`../2026-12-10-R26-ring-over-channel-rows/README.md`) wrote each candidate word in a server's channel list, then
pressed Down and then Up. It judged a slot real if the ring ended anywhere but one row down. R26 never checked that
this trigger detects a real slot. T47 runs that positive control.

## Result

The positive control passes. On the real ring slot of a server's channel list (chain A, the slot `ring_slot.rs` walks),
R26's trigger detects the slot. With rows 1 and 2 of the same kind, the write sends the ring to row 2. With different
kinds, the ring vanishes. Both count as a hit by R26's rule.

R26's trigger: with the ring one row down from the open channel, write row 2's value, press Down, then Up. With no
write, Down then Up ends on row 1. After the write, with same-kind rows (run 2), it ends on row 2. The clean trial of
R26's exact id-only poke from row 1 is run 2's A, one same-kind pair. Run 1's B started with no ring showing, not from
row 1.

Two caveats for reading R26:

- R26's poke writes only the 4-byte id word. When the two rows have different kinds (the word before the id, see B97),
  the poke makes a key that names no row. The ring then vanishes at the next Down and does not come back with Up.
  R26's rule ("anything but one row down") still counts that as a hit, but its stated expectation ("ending two rows
  down") would not match.
- Judging by the ring's y position alone can miss a hit. Near the bottom of the list, Down scrolls the list. In run 2
  the ring ended at y 633-668 after the write, the same y as row 1 before the write, though it was on row 2. The key
  read from the slot is reliable, the y position is not. R26 said Down moved the ring 34 px, so its list probably did
  not scroll, but this was not checked.

So the trigger itself does not explain R26's negative result. A real slot word written with a neighbour's value would
have shown, here, on one server, in two starts of this build. Whether that held in R26's own run is not known (see Not
verified).

## How it ran

- Discord Phoenix was signed in on this computer (omarchy-desktop). `vimcord-check` printed "Discord is signed in".
- Command: `R30_AREA=t47 python3 journal/2026-12-10-R30-ring-row-miss/tools/launcher.py <work dir> <repo>`. Run 2 used
  `T47_ORDER=ba`. The launcher reads chain A and pokes the slot through /proc (`ctl.py` chain and poke), the same path
  R26 and R30 used. No runtime probe and no rebuild of Rust code was needed.
- The steps are in `tools/check-t47.sh`, beside this README (committed). They were sourced through a temporary line in
  `scripts/dev-linux/vimcord-check.sh`, reverted afterwards. Ring position comes from R30's `ring.py` (ring pixels
  0, 176, 244 at 1280x800).
- Steps: Escape, Ctrl+Alt+Down twice, `2` (ring on the open channel, row 0). Then Down (row 1), Down (row 2), Up
  (row 1), reading the kind and id of rows 1 and 2.
- Negative control: Down, Up with no write.
- (A) R26's exact write: the id word alone at the slot, set to row 2's id.
- (B) The whole 8-byte key, kind then id, written at the slot minus 4, as `ring_row` writes it.
- Each write was followed by 0.3 s with no key, then Down, then Up.

## Numbers

Chain A found one page at every read (header 0x4071).

Run 1 (A first, then B):

- Row 1: kind 5, id 0xd9 (217). Row 2: kind 3, id 0x65 (101). The kinds differ.
- No write: Down, Up ended on row 1 (id 0xd9, ring y 633-668).
- A (id word 0x65 written, kind stayed 5): the slot read 0x65 at once, and the ring was still on row 1 at +0.3 s.
  Down: slot 0x9 (kind 1), no ring anywhere. Up: slot 0x9, no ring. Three more Ups did not bring it back.
- B (whole key kind 3, id 0x65, written with no ring showing): Down: slot 0x6d, ring y 667-702. Up: slot 0x65 (row 2's
  key), ring y 633-668.

Run 2 (B first, then A, `T47_ORDER=ba`):

- Row 1: kind 3, id 0xe9 (233). Row 2: kind 3, id 0xed (237). Same kind.
- No write: Down, Up ended on row 1 (id 0xe9, ring y 633-668).
- B (whole key of row 2): ring unchanged at +0.3 s. Down: slot 0xe5 (the row after row 2), ring y 667-702. Up: slot
  0xed (row 2), ring y 633-668.
- One Up back to row 1: slot 0xe9, ring y 599-634. The list scrolled.
- A (R26's id-only poke of 0xed): ring unchanged at +0.3 s. Down: slot 0xe5. Up: slot 0xed (row 2), ring y 633-668.

Both runs: `vimcord-check` printed "passed: no panic, every key had its effect". The launcher logged exit 1, as in T46,
B97 and T71. Not looked into.

## Cleanup

- The temporary source line in `vimcord-check.sh` was reverted.
- The run folders (screenshots of a server's channel names) were deleted unopened, except through `ring.py`. No
  screenshot is committed (AGENTS.md privacy rule).
- `/tmp/sunbird-vimcord-check.log` was deleted. No discord-phoenix process was left running.
- The installed `vimcord.wasm` is a dev pack of this branch. Its plugin code is the same as main.

## Not verified

- Whether R26's own run (another start, its build unnamed) had rows of the same kind around its ring, and whether its
  list scrolled on Down. R26 kept no keys or screenshots.
- Other servers (one server, two starts), other Discord builds, Windows and macOS.
- R26's exact timing. Here each key was followed by a 1 s wait (Down, 1 s, Up, 1 s). R26 does not say how long it
  waited.
- Why the launcher logs exit 1.

## Next

- Nothing left for this control. A new search for the channel-list slot is not needed: T39 and T46 reach it through
  chain A.

## First attempt (logged out)

- Earlier on 2026-12-14, `VIMCORD_CHECK_AREAS=dm_ring sh scripts/dev-linux.sh vimcord-check` ran while Discord Phoenix
  was logged out. It opened on its login page, and every step failed. The check exited 1.
- The screenshots were deleted, because the QR code on the login page is a login code. The Discord log was deleted
  too. No code was changed.
