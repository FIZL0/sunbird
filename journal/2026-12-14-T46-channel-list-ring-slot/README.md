# T46: run the check R24 skipped: the ring slot in a server channel list

## Question

R24 (test the row ring slot found in R21 over DM rows and a server channel list) skipped its check "ring slot in a
server channel list". R24's heap diff found no slot there, so it never ran the test of writing the slot after `j`
opens the next channel.

## Result

Met, with one condition: the ring draws at the list's next update, not on the write alone. On a server's channel
list, `ui.ring-row` (crates/runtime-desktop/src/ring_slot.rs, with B97's fix) drew the ring on the written row once
the pointer moved over the list. That included the newly opened row after `j`.

- As on the DM list (B97), the ring stayed where it was at +0.3 s and +1.3 s after the write.
- At every read, ring.py found one ring, in the channel list column (x 84-352), never on the composer.
- The slot was found through chain A (T39's walk), not by R24's heap diff. T39 showed chain A reaches the channel
  list's slot, so a new heap diff was not needed.

## How it ran

- Discord Phoenix was signed in on this computer (omarchy-desktop). Its data folder was
  ~/.local/share/discord-phoenix, the default vimcord-check now picks (`LIBDISCORD_DATA_DIR` from `DATA`'s parent in
  scripts/dev-linux/vimcord-check.sh).
- Command: `R30_AREA=t46 python3 journal/2026-12-10-R30-ring-row-miss/tools/launcher.py <work dir> <repo>`. The
  launcher runs `scripts/dev-linux.sh vimcord-check` with VIMCORD_CHECK_AREAS=t46 and reads chain A from /proc after
  each step. The ring position comes from the R30 tools' ring.py (ring pixels 0, 176, 244, at 1280x800).
- Temporary probe, reverted before the commit: B97's probe thread (`../2026-12-14-B97-ring-row-id-per-start/tools/probe.rs`)
  pasted into ring_slot.rs and started in lib.rs start(), plus a source line in scripts/dev-linux/vimcord-check.sh.
- The steps are in `tools/check-t46.sh`, beside this README. It is committed, as B97 kept its tools, and reuses B97's
  check-b97.sh helpers.
  1. Escape, Ctrl+Alt+Down twice, `2`: the channel list of one server, with the ring on the open channel.
  2. Read keys with `ringed-row`: the open row, the row below it (Down), and the row 2 above the open row (3 Up).
  3. Write 1: from the row 2 above the open row, write the key of the row below.
  4. Down, `2` again, `j`, then Write 2: write the key of the newly opened row.

## Numbers

Chain A found one page at every read (header 0x4071). Ring y ranges are in px.

- After `2`: slot 0xd8 (the open channel), key 0xD8_00000007, ring y 683-717.
- Down: slot 0x162, key 0x162_00000003, ring y 667-702. The list scrolled; the open channel was near the bottom.
- 3 Up: slot 0x73, key 0x73_00000005, ring y 559-594.

So channel rows have several kinds (3, 5, 7), not one kind. The key has to be read from the row, as B97 said.

- Write 1 (0x162_00000003, from 2 above):
  - The slot read 0x162 at once. The ring stayed at y 559-594 at +0.3 s and +1.3 s.
  - After the pointer moved over the list, the ring drew at y 667-702, the written row. It stayed after the pointer left.
  - Down: slot 0x3a, ring at y 667-702. The list scrolled one row, so the next row sits there.
- `2` again: the slot and the ring did not change (0x3a, y 667-702). R24 saw `2` put the ring on the open channel; here
  it did not. Not looked into.
- `j`: the title changed, so the next channel opened. The slot stayed 0x3a and the ring stayed at y 667-702, on the
  row below the opened channel. A screenshot crop after `j` showed the opened channel highlighted at y about 633-668,
  with the ring on the row below it. So `j` opened the row below the first open channel, whose key Write 2 uses
  (read before Write 1; a key holds for the whole start).
- Write 2 (0x162_00000003, the newly opened row):
  - The slot read 0x162 at once. The ring was unchanged at +0.3 s and +1.3 s.
  - After the pointer moved over the list, the ring drew at y 633-668, the newly opened row. It stayed after the
    pointer left.
  - Down: slot 0x3a, ring at y 667-702. Discord stepped from the written row.
- vimcord-check printed "passed: no panic, every key had its effect". The launcher logged exit 1, as in T71 and B97.
  Not looked into.

T39 (2026-12-11) had seen, after `j`, a write of a row that was not the newly opened one. The slot stayed at 9 with no
ring. That was before B97's key fix, which wrote a bare id. This run wrote the opened row's whole key, and it drew.

## Cleanup

- The probe lines were reverted. Apart from this journal, git status was clean.
- The screenshots and crops were looked at and deleted. They show a server's channel names, so none is committed.
- The Discord log /tmp/sunbird-vimcord-check.log was deleted.
- The installed vimcord.wasm is a dev pack of this branch. Its plugin code is unchanged from main.

## Not verified

- The ring drawing with no update after the write. It did not, within 1.3 s. It needed a pointer move over the list, as
  in B97. A Down right after the write, without a pointer move, was not tried.
- Through the plugin's wasm ui import. The probe called ring_slot directly, as B97's did.
- Other servers (one server only), other Discord builds, Windows and macOS. The call is Linux only.
- Why `2` did not put the ring back on the open channel, and the launcher's exit 1.
- A committed screenshot. There is none, because the pictures show a server's channel names (AGENTS.md privacy rule).

## First attempt (logged out)

- Earlier on 2026-12-14, `VIMCORD_CHECK_AREAS=dm_ring sh scripts/dev-linux.sh vimcord-check` ran while Discord Phoenix
  was logged out. It opened on its login page ("Welcome back!", email and password fields, QR code). Every step failed:
  Ctrl+K Return opened no channel, `1` and `2` left the status bar as it was, and 6 `j` opened no DM.
- The banner read "This build expires in 6 days" (about 2026-12-20).
- The screenshots were deleted, because the QR code is a login code. The Discord log was deleted too. No code was changed.
- T39 (`../2026-12-11-T39-ring-row-channel-list/README.md`) had found the slot on a server's channel list. The written
  id was held, and the ring moved only at the next Down. The `j`-then-write step was still open.
