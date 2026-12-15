# B108: chain A misses on every start

## Question

T79 saw chain A (ring_slot.rs, T39's walk) miss in 5 of 5 starts. What do the entries point to on a miss?
Can chain A reach the list's slot again, or is there a second path?

Check: with T79's tools, 3 starts in a row print "T79 server N: HIT" for at least one server, and the DM list's
ringed_row reads a key.

## Result

Done. A second path finds the page when chain A misses. The fix is in crates/runtime-desktop/src/ring_slot.rs.

- Four starts in a row passed the check. Each start printed "T79 server N: HIT" for 6 of 6 servers.
  The DM list's ringed_row read 3 keys each time.
- Chain A missed on every read in starts 1 and 2. The heap scan found the page in both, and the kept page
  covered the rest. Chain A hit in starts 3 and 4.
- vimcord-check passed in all four.
- Chain A itself is unchanged. Changing its offsets cannot make it hit, so the fix adds a scan.

## Why T46's check missed it

T46's check was "ring slot in a server channel list" (R24's skipped check). It ran one start, and chain A hit in
that start. It did not check "chain A finds the page across starts".

The miss is per start: in B108's 16 starts chain A missed on every read in 7 and hit on every read in 9. One start
cannot show that. T79's 5 of 5 misses are unlikely at that rate (about 3%, as T79 said), but the build and the code
were the same as T46's, and B108's starts on the same build hit again, so nothing found points to a change since
T46.

## What I did

- Read what the entries point to on a hit start and on a miss start.
- Wrote a scan of the main heap for the page. The first version needed a signature word. It failed when the
  word was 0, so I made the signature a tie-break only.
- Tested the final rule on the saved snapshots (tools/scan_replay.py), then on live starts with T79's tools
  (tools/check-b108.sh).
- Added unit tests for the scan and the fallback.

## Numbers

What the entries point to:

- The static's 0x90-byte chunk is not an array of like pointers. Words 0 and 1 are the same two constants in
  every start: 0x1e6bf89468ae7d65 and 0xe52948e29eedf430.
- The rest comes in groups of four: pointer, 0x11c, 0x11c, 0xc; pointer, 4, 4, 0xc; pointer, 0, 0, 0xc; last
  word 0x2f.
- Entries 4, 8 and 12 are those pointers. They point to buffers.
- In a hit start (run 1), entry 8 pointed at the start of a 0x1560-byte malloc chunk. Entry+5248 (Z) was the
  start of a 0x2e60-byte chunk. Z+6440 held page+0x10.
- Entries 3, 4 and 12 point into the middle of other buffers. No chunk header sits before them.
- Chain A reads fixed offsets inside buffers whose contents differ per start. On a miss, no buffer has the object
  at its start. So the words it reads are not pointers. Entry 3's "page pointer" 0x480000026024848d is the same
  non-pointer word in hit and miss starts.

The heap scan:

- It reads the [heap] line of /proc/self/maps in 1 MB steps. It checks 16-byte alignment.
- It looks for chunks whose header is 0x4070 or 0x4071. Main arena chunks never set malloc bits 2 or 4.
- A chunk is the page if its slot holds a row key. The slot is at page+0x3fdc, with the kind word before it.
  A key needs kind <= 0xffff and id 1..=0xfffff.
- If one chunk matches, that is the page. If several match, the one holding 0xf09ef138a17def23 at page+0x3fc8 is
  chosen. Otherwise the scan is refused (ManyPages).
- The page stays put within a run, so the page found is kept for later calls while its header and key still check out.

First version, not kept: it required the word 0xf09ef138a17def23 at page+0x3fc8. In run 1 that word was there.
In after-start t79-2 it rescued servers 1 and 2. From server 3 on, both missed. A held start (b108t79-1) reproduced
it on its first try. The page was still there, with header 0x4071 and slot ids 0xa0, 0xb8 and 0xe3 on three rows.
But the word at +0x3fc8 was 0. Only 2 chunks in [heap] had a 0x407x header: the page and a 0x4075 (data, not a
chunk). So the signature became a tie-break only.

Run 1 (area b108, a hit start): 7 chunks with a 0x407x header in all memory. One of them is in [heap], and it is
the page. Only its slot changed between rows (0x35, 0xd6, 0xb4, kinds 29, 7 and 3).

Misses before the fix, on main's chain A:

- The launcher's replay of chain A (the same walk as main's code) missed on every read in starts t79-2 (38 reads),
  b108t79-1 (29 reads), and after-1 and after-2 (61 reads each).
- The runtime logged "chain A missed (NoPage)" in those starts.
- In b108t79-1 with the first version, T79's check printed "T79 server 3: MISS (no key read)" through server 6.
- My first before-run on main hit 6 of 6 servers. So the miss is per start, not per server.
- Six more starts (miss-1 to miss-6, area b108miss, 12 servers each, first version): all read keys. Chain A
  missed in 3 of the 6, and the scan found the page each time.

After the fix (final code), 4 starts in a row, run by tools/after.sh: R30's launcher.py with R30_AREA="t79 b108",
that is T79's own tools/check-t79.sh steps and then the b108 area's DM list reads, with B97's probe pasted in:

- Each start printed "T79 server N: HIT" for 6 of 6 servers.
- The DM list's ringed_row read 3 keys each time.
- Chain A missed on all 61 replay reads in starts 1 and 2. The scan found the page once in each, and the kept
  page carried the rest.
- Chain A hit in starts 3 and 4.
- No "both missed" line appeared in any of the 4 starts.

Unit tests: 21 ring_slot tests pass. New tests cover:

- The scan finds the one page with a key.
- A signed page between two others is found.
- Chunks with no key, or with a non-main-arena header, are not the page.
- An unreadable heap step is skipped.
- A chain miss falls back to the scan.
- The kept-page check.
- The [heap] range is read from maps.

## Before and after

- Before: in a start where chain A misses (7 of B108's 16), no key was read on main's code, and T79's check
  printed "MISS (no key read)" (T79's 5 starts; b108t79-1 from server 3 on).
- After: chain A or the scan finds the page in every start tested. T79's check printed HIT for all 6 servers
  in each of 4 starts, and the DM list read keys.

## Cleanup

- The probe lines and the temporary source lines were reverted.
- Heap snapshots (about 620 MB each) were deleted.
- Screenshots were not looked at. They are in the scratch directories and will be deleted.
- The installed vimcord.wasm is a dev pack of this branch. Its plugin code is the same as main.
- Committed tools are in tools/: check-b108.sh (areas b108, b108miss, b108t79), find_page.py, dump_pages.py,
  find_sig.py and scan_replay.py.

## Not verified

- The scan's cost in time. It was not measured. The [heap] range was 41 to 53 MB. While the slot holds no key
  (id 0), the kept page fails its check and every call walks and scans again, and is refused.
- That Discord never frees the page and reuses its memory for another 0x4070 chunk with key-like words at the
  slot. The kept page is checked only for its size and a key shape, so such a reuse would get a wrong write.
  R30 saw the page stay put within a run; nothing showed it moving.
- Other Discord builds. The constants may differ per build.
- Windows and macOS. The code is Linux only (F50).
- Whether the bounds 0xffff and 0xfffff always hold. Kinds seen were 1 to 0x25, and ids went up to 0x162.
- The wait-only and other-server ring checks that T79 left. T79 reopens after this lands.
- The scan on the user's own window size. Only 1280x800 headless was tested.
