# T137: write control in a server's channels pane on 2.0.101652

Result: met. The check R81 skipped (measure the ring page layout) was run as a write control in a server's channels
pane. Discord steps from the written row there too: 4 of 4 writes did, both through /proc/<pid>/mem and through the
runtime's own ring_row. No product change, no follow-up needed.

## Setup

Scratch copies of the staged build 2.0.101652 (GNU build ID e1e97e733f12496139c453c9003739af10b7ee64) and of the
data folder. Headless vimcord-check at 1280x800 under R30's launcher.py with R30_AREA=t137; one start, one server.

Main's code with the layout V2_0_101652 (B174), plus two temporary things, both reverted: B97's probe thread
(tools/probe.rs in ring_slot.rs, started in lib.rs start()) and a source line for tools/check-t137.sh in
vimcord-check.sh. tools/slot.py finds the page from outside by the same heap scan and reads or writes the slot.

Only the ring moved in the channels pane: Up, Down and pointer moves. No Return, no j/k, no channel opened or joined
from the list. To get there the check opened the last channel and pressed Ctrl+Alt+Down twice.

## Page

The outside scan of the 32 MB heap found exactly 1 page with a key (size 0x4180, slot 0x40d4). The runtime's scan
found the page too, in 8.0 ms; ringed_row gave the same key as the outside read.

## Rows

All kind 3. Ring y at 1280x800:

- row 0, id 0xa2, y 293-328
- row 1, id 0xf6, y 327-362
- row 2, id 0xf3, y 361-396
- row 3, id 0xd7, y 395-430
- row 4, id 0xe1, y 429-464
- row 5, id 0xe4, y 476-507

The rows are text and voice channels and, at row 5, a collapsed category. Ids do not rise down the list.

## Writes

| # | Written through | Ring before | Wrote | Ring at +1 s | Then |
|---|-----------------|-------------|-------|--------------|------|
| 1 | /proc/<pid>/mem | row 5 | row 2 | still row 5 | Up to row 1 (a plain Up would be row 4) |
| 2 | /proc/<pid>/mem | row 1 | row 4 | still row 1 | Down to row 5 (a plain Down would be row 2) |
| 3 | ring_row | row 5 | row 2 | still row 5 | Up to row 1 |
| 4 | ring_row | row 1 | row 4 | already drawn on row 4, no key | Down to row 5 |
| 5 | ring_row | row 5 | row 2 | pointer moved over the list and away: ring drawn on row 2 (y 361-396) | none |

Writes 1 to 4 are the 4 of 4 above; write 5 had no key step. The probe compares the slot's key only: the ring's places
were read by hand from the ring pixel rows it printed.

## Seen beside it

The signature word at page+0x40c0 was 0x988b8ddfb4a22f65 at every read except the last (after the pointer move),
where it differed. The same page still held the right key. ring_slot.rs uses the word only to pick between several
pages and never requires it, so nothing failed. With two candidate pages at such a moment the scan would refuse
(ManyPages).

## Run

vimcord-check passed, exit 0, no panic.

## Cleanup

The temporary lines were reverted. The scratch build, the data folder copy, the screenshots and the logs were
deleted (they held private chats). The installed and staged Discord and the real data folder were not changed.

## Not verified

- More than one start, and more than one server, on this build.
- A channels pane that had scrolled (this one fit the window).
- Why write 4 drew without a key, and why the signature word changed.
- Writes through vimcord's own wasm ui import (the probe called ring_slot directly).
- Windows and macOS (the ring slot is Linux only).
