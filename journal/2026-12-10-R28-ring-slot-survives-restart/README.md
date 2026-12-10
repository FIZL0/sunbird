# R28: a path to the ring slot that survives a restart

## Question

The ring slot (the word behind the blue row ring, R27) sits at a different heap offset every run (0xe5522c, 0xBF58FC,
0xA0D22C). Is there a struct around it, and a pointer chain from the binary's data, that finds it again in a new run?

Result: yes. A chain derived from runs 1 and 2 found the slot in run 2 (one hit, the word the diff test had found), and
in run 3 it was used blind (no diff): writing the word it found moved the ring. Research only, no product change.

## What I did

- Same setup as R27 (headless sway 1280x800, `vimcord-check` with the temporary probe area, `launcher.py` subreaper
  with a socket for snap/peek/poke, ring pixel (0,176,244)). The probe line in `vimcord-check.sh` was removed again.
- Run 1: 8 heap snapshots at Friends / Message Requests / Nitro, `diff3.py` (word size 4) gave 12 words holding
  105/106/107. Positive control: write 108 (Shop), Down then Up: exactly one word moved the ring, heap +0xD042AC
  (address 55cbef6ef2ac). The other 11 did nothing.
- The struct: the slot is in a glibc malloc chunk of size 0x4070 (user size 0x4060, 16 KB) at user+0x3fdc, 0x84 bytes
  before the chunk's end. Before it sit u32 row ids (0x14094, 0x13f21 ...) and 0x08 words, after it a pointer.
  The neighbour words are the same in run 2 (ids differ, the layout and constants such as 0xf09ef138a17def23 do not).
  Run 2's slot was also at user+0x3fdc of a 0x4070 chunk. So the offset inside the chunk is fixed; only the chunk moves.
- Pointers to the slot's own neighbourhood are few (14 into slot-0x400), but about 4,900 point into the chunk
  (many objects hold a pointer to its start), so it is a shared page, not a single owner's field.
- `graph.py` walks the heap's malloc chunks, builds the pointer graph (heap, other anonymous regions, and the binary's
  rw-p data) and does a reverse BFS from the chunk to the binary data. Run 1: 126 binary-rooted paths, 17 within 4 hops
  (`tools/chains-run1.json`). Run 2: 12 within 4 hops. No chain was identical in the two runs, but several shared the
  same static root, and two differed in one array index only.
- The chain that survives (call it A), offsets from the binary's load base (the first mapping, file offset 0):
  1. `X0 = *(u64*)(base + 0x18ae00a8)`: a static, pointing to a 0x90-byte chunk (an array of pointers).
  2. For the entry `Y = X0[i]`: i differs by run (96 in run 1, 64 in run 2, 96 in run 3), so scan all the entries.
  3. `Z = *(u64*)(Y + 5248)`.
  4. `*(u64*)(Z + 6440)` = page + 0x10, so `page = that - 0x10`.
  5. `slot = page + 0x3fdc`. Check: the 8 bytes at `page - 8` read 0x4071 (the chunk header). In runs 2 and 3 exactly
     one entry of X0 passed that check.
  Chain B (static 0x18afde98) also hit the same page in run 2 (three entries of its array, all the same page) and gave
  no hit in run 3 (`follow2.py`).
- Run 2 (separate restart): chain A from run 1 found one hit, page 55c178442250, slot 55c17844622c: the same word the
  diff-and-write test had found (the ring moved to Shop after the write and Down+Up).
- Run 3 (third restart, blind, no snapshots or diff): `follow2.py` printed the slot 55fc8eacd53c. The word read 0x6a
  (Message Requests). I wrote 0x6c: no change after 1 s with no trigger, then after Down+Up the ring went from y 174-217
  to 254-297 (Shop), and the word read 0x6c. Writing 0x6a back and Down+Up put the ring back at 174-217.
- All three runs on the same binary (`discord-phoenix`, build in `~/.local/opt/discord-phoenix`). Static offsets belong to
  that build.

## Findings

- The slot is a fixed offset (0x3fdc) inside a 16 KB malloc chunk whose address moves per run. Chain A (a static in the
  binary's data, then four pointer reads) reached it in runs 2 and 3. Only run 3 was blind: the chain's shape (the
  scan over the first array) was made after comparing the chains of runs 1 and 2, so run 2 confirms it and does not
  predict it. Run 1 is where the chain came from, not a test of it.
- The chain needs one scan: the index in the first array differs per run. The page header check (0x4071 at page - 8)
  picked the right entry each time.
- The numbers (static offset 0x18ae00a8, Y+5248, Z+6440) are build-specific. A product would need to recover them
  per build, e.g. by finding the static through the page signature, or by scanning the heap for the 0x4070 chunk whose
  words at user+0x3fc4.. match (not tried).

## Not verified

- A different build of `discord-phoenix`: the offsets will change.
- The server channel list slot through this chain: R27 found it is the same word, and this run only wrote it on the DM
  list.
- Whether the page's address ever changes within a run (list reload, server switch): the chain was only read once per run.
- More than one blind run (only run 3), and the DM list only (not the server channel list) for the chain.
- Uniqueness of the chunk size 0x4071 header check beyond the chain (any chunk of that size passes it; the chain's
  pointers made it unique in runs 2 and 3), and the chunk signature across the heap (a heap scan for it was not run); and Windows or macOS.

## Next ideas

- File a feature: vimcord (or a runtime key API) sets the ring by reading chain A and writing the slot, falling back to
  a signature scan for the 0x4070 page when the chain's check fails.

## Cleanup

- Snapshots (about 5 GB per run), full screenshots and shots folders were deleted: they showed private chats. Only
  ring-pixel positions were kept. Headless sway and Discord were ended after each run. I waited for another agent's
  Discord check to end first.
- `tools/` has the scripts (`ptrscan2.py`, `chunk.py`, `graph.py`, `follow2.py`, plus `launcher.py`, `ctl.py`,
  `diff3.py`, `ring.py` from R21/R27) and the chains found (`chains-run1.json`, `chains-run2.json`, offsets only).
