# T39: ui.ring-row on a server's channel list

## Question

Does `ui.ring-row` (chain A in `crates/runtime-desktop/src/ring_slot.rs`) find the slot and write it on a server's
channel list? F47a's live run only covered the DM list.

## Result

Partly. The call reaches the channel list's slot: the walk found it in every call (one page, header 0x4071), at the
same address as the DM list's slot in the same run. Every call returned Ok, and the slot then held the written id.
But the call never drew the ring by itself on the channel list, unlike F47a's DM list run (where the ring moved on
the call alone). It moved only with the next Down.

In run 2, `ring-row` on a2 (id 124) left the ring on a0 for 1.5 s with no key. Then Down put slot 202 (a3) and the
ring on a3's row. Discord stepped from the written row and skipped a1. This matches R30's DM list finding (the ring
moves at the next redraw) and R27's case a.

Two results do not fit. In run 2, after a write of a1 with the ring on a3, Up changed neither the slot nor the ring
(expected a0). And after j opened the next channel, a call on a2 left the slot at 9 with no ring drawn. That call wrote
a2, which was not the newly opened row, so it is not the same test as R27's case e.

## What I did

- Ran `scripts/dev-linux.sh vimcord-check` on headless sway at 1280x800, with the Linux discord-phoenix build R28
  measured and a dev-fast loader built from this branch plus the probe.
- The probe was temporary and never committed. It added a debug shell route in `crates/runtime-desktop/src/lib.rs`:
  `GET /probe/ring` reads the slot, and `POST /probe/ring?id=N` calls the real `ring_slot::ring_row(id)`. A `. check-t31ring.sh`
  line in `scripts/dev-linux/vimcord-check.sh` ran the steps. `check-t31ring.sh.txt` beside this file is the last
  version, as run 2 (areas t31chan, t31dm) and T31's run 3 (area t31force) used it. Run 1 used an earlier version, not
  kept: it learned v0 to v3 with Down from the open channel, used the pointer trigger below, and its loops were Down
  and Up with 4 s header polls. The t31dm and t31force areas serve T31 (header 0x4070), not this check. Both the line
  and the route were reverted afterwards.
- Ran with VIMCORD_CHECK_AREAS="t31chan t31dm" (runs 1 and 2). The ring position comes from R30's `tools/ring.py`.
- Opened the server by Escape, Ctrl+Alt+Down twice, then 2. The open channel was the last row in view. In run 2, rows
  a0 to a3 were learned with 3 Up, then Down (a3 the open channel).
- Run 1 also moved the pointer over the list as a redraw trigger, as R30 did in the DM list. The slot then read 9 and
  the ring vanished, and later Down and Up did nothing. So run 1's later steps say nothing about the write. Run 2
  dropped the pointer trigger.
- Looked at the screenshots and deleted them (they show chats). Deleted the Discord logs.

## Tried and failed

- The pointer move as a redraw trigger, in this layout (run 1, above).

## Not verified

- Why Up after a write did nothing in run 2 (once), while Down works.
- Whether the call alone draws the ring on the channel list in some state (it did not in any step here).
- R27's case e with the open row's id, through the call.
- Other servers and layouts (one server only), other Discord builds, and Windows or macOS (the call is Linux only).

## Next

- Read why Up after a write does nothing, with the ring on a fresh row.
- Run R27's case e with the newly opened row's id.
- Repeat the channel list steps on a second server.
