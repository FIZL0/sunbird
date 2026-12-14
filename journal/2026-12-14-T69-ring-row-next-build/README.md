# T69: ring-row read on Discord's next build

## Question

T48 (`../2026-12-14-T48-ring-slot-chain-checks/README.md`) left one check: chain A on another Discord build. T69 is to run a `ring-row` read once Discord's next build lands (the current one expires about 2026-12-20) and Discord is logged in. Expect the walk to fail, then recover chain A's static with R28's `tools/graph.py`.

## Result

Not run yet. The precondition is not met on 2026-12-14. The installed build is still the one R28 measured: `~/.local/opt/discord-phoenix/bin/discord-phoenix`, file dated 2026-10-15, sha256 8eccb060f0b9751f2d7f814481c3661d9c30c1acd33c973aecde1b84ad7771df (same as T48 recorded). The install folder was last written 2026-12-07. Discord Phoenix is also still logged out. T41 asks the person to log in, and it has been blocked since 2026-12-14 00:14. The task is parked until 2026-12-21, a day after the expected build expiry, to try again.

## What I did

- Read T48's journal.
- Checked the installed binary's date and sha256.
- Checked T41's state (still blocked on login).
- Did not start Discord: same build, so a run would only repeat what T48 and earlier runs already measured.

## Not verified

- Chain A on another Discord build: no other build is on this machine yet, and Discord is logged out.
- Whether the new build installs itself or needs a person to install it: unknown. Nothing on this machine updates `~/.local/opt/discord-phoenix` on a schedule that I found.

## Next

On or after 2026-12-21, check the sha256 again. If it changed and Discord is logged in, run a `ring-row` read (expect failed, since offsets are per build). Then recover the static with R28's `tools/graph.py`, or scan the heap for the 0x4070 page by its words, and update the `crates/runtime-desktop/src/ring_slot.rs` constants in a follow-up task.
