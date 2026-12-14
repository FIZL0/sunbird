# T48: R28's skipped checks for chain A

## Question

R28 (`../2026-12-10-R28-ring-slot-survives-restart/README.md`) found chain A, a pointer path from a static in the
binary's data to the ring slot. It skipped three checks: chain A on the server channel list slot, chain A on other
Discord builds, and chain A in more than one blind run. T48 runs them.

## Result

Two of the three are already covered by later runs that walked chain A, most of them through the product code
(`crates/runtime-desktop/src/ring_slot.rs`, from F47a). The third, another build, could not be run. No new live run was made. No code changed.

- Server channel list slot: T39 (`../2026-12-11-T39-ring-row-channel-list/README.md`) walked chain A on a server's
  channel list in two runs. The walk found the slot in every call (one page, header 0x4071), at the same address as the
  DM list's slot in the same run. Every write landed: the slot held the written id. The ring moved only at the next
  Down, not on the call alone. That is a redraw question (R30), not a chain question.
- More than one blind run: every run after R28 that walked chain A did it blind (no snapshot, no diff), each in a fresh
  Discord start. F47a's live run, T31's runs 1 to 3 and T39's runs 1 and 2 used `ring_slot` itself (F47a, DM list: the
  write of Shop moved the ring on the call alone, within 1 s). R30's runs A, B and C replayed chain A from
  `/proc/<pid>/mem` with R30's own tools, not through the product code (every read hit in B and C; in A the page was
  right but its header flipped 0x4071/0x4070, the PREV_INUSE bit, fixed by B84). That is at least eight blind starts on top of
  R28's run 3. All of them found the same page layout (slot at page + 0x3fdc).
- Other builds: not run. This machine has one discord-phoenix build only, `~/.local/opt/discord-phoenix/bin/discord-phoenix`
  (file dated Oct 15, sha256 8eccb060f0b9751f2d7f814481c3661d9c30c1acd33c973aecde1b84ad7771df). It is the build R28
  measured. `ring_slot.rs` still holds its offsets (entry next 5248, page pointer 6440, slot 0x3fdc). No other build is on
  this machine or in a recorded host (`agent-runner hosts` lists none).

Discord Phoenix here is logged out. T47 and T61 ran on its login page on 2026-12-14, and T41 already asks the person to
log in. So no live run of any kind is possible now.

## What I did

- Read the journals of R28, T39, F47a, R30, T31 and T47.
- Checked the installed build: one binary, and its sha256.
- Ran `agent-runner hosts`. It lists no other host.
- Checked `ring_slot.rs`'s constants.
- Did not start Discord. T61 found it logged out a minute before this check, on 2026-12-14 at 01:33.

## Not verified

- Chain A on another Discord build. There is no other build here, and Discord is logged out. F47a expects the chain's
  checks (array chunk size, page header) to fail on another build, and the call to return failed, not crash. That is
  untested.
- Other servers than T39's one, Windows and macOS. The call is Linux only.
- Whether the page moves within a run after a list reload or a server switch, beyond what R30 and T39 read. R30 saw
  the page not move within a run.

## Next

T47 saw the banner "This build expires in 6 days" on 2026-12-14, so a new build should arrive around 2026-12-20.
Once that build is in place and Discord is logged in again, run a `ring-row` read on the new build. Expected: the walk
returns failed, because the offsets are per build. Then recover the static offset for the new build with R28's
`tools/graph.py`, or scan the heap for the 0x4070 page by its words.
