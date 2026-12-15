# T84: the heap scan's time cost

## Question

B108 added a heap scan (crates/runtime-desktop/src/ring_slot.rs, scan_heap) that finds the ring page when
chain A misses. B108 did not measure what the scan costs in time on the first call after a miss. [heap] was
41 to 53 MB in B108's starts.

## Result

The scan takes about 12 to 20 ms over a 53 MB test buffer here (about 0.3 ms per MB), and 17 to 21 ms over
Discord's own 41 to 44 MB heap (about 0.4 ms per MB), all at a load average of 41 to 94. Once the scan finds
the page, the kept page saves the walk and the scan on later calls, so a key press usually waits on it once
per run. While the slot holds no key (id 0), every call scans again (see Numbers).

The logged time is the walk's and the scan's together. The walk took 0.0 ms in the probe, so it is the scan's.

- live_slot now times find_page (chain A's walk, then the scan). Two log lines name the time: "ring row:
  chain A missed (...); the heap scan found the page at 0x... in N ms", and "...and so did the heap scan (...)
  in N ms". A chain A hit logs nothing, as before.
- A new test, the_heap_scan_finds_the_page_in_53_mb_of_live_memory, runs the scan on a 53 MB buffer.

## What I did

- Added the timing to live_slot and the two log lines in ring_slot.rs.
- Added the test in ring_slot_tests.rs (Linux only). It fills a 53 MB 16-aligned buffer with xorshift words,
  so the pages are mapped and look like mixed heap data. It puts a 0x4071 header and a key near the end, then
  runs scan_heap with the Live reader (process_vm_readv in 1 MB steps, the reader Discord uses). It asserts
  that the page is found and prints the time. It asserts no time bound, since a loaded machine would break one.
  Run it with: cargo test --locked -p phoenix-runtime-desktop --release live_memory -- --nocapture
- Ran the test six times for the bench numbers.
- Ran one vimcord-check start (release build, VIMCORD_CHECK_AREAS="box scroll cursor_walk", passed) with a
  temporary probe (tools/probe.rs). The probe was pasted into ring_slot.rs and called at the top of start() in
  lib.rs. It was reverted and never merged. It ran scan_heap directly on Discord's own [heap], 4 times, 40 s apart.

## Numbers

Bench, release, 53 MB test buffer, 16 cores, load average 41 to 94 from other agents' builds:

- 20.4, 12.0, 12.2, 14.4, 17.2, 14.8 ms. Median about 14.6 ms.

Live, probe on Discord's [heap]:

- 41.3 MB in 18.1 ms
- 43.2 MB in 21.0 ms
- 43.7 MB in 18.9 ms
- 44.0 MB in 17.4 ms

Each time the scan found the page, at the same address chain A gave. Chain A hit in that start (walk 0.0 ms),
so the new "heap scan found ... in N ms" line did not fire live.

While the slot holds no key (id 0), the kept page fails its check, so every call scans again at this cost (B108's
note). The time on each "so did the heap scan" line now shows that cost.

## Not verified

- The new log line in a live start where chain A misses. The one live start hit chain A, so the scan's live
  time came from the probe. More starts were not run: other agents held the shared Discord for most of an hour.
  The first two check tries were refused for that reason ("Discord Phoenix is running; close it first"). A retry
  got in on its 5th try. The Discords were other sessions', so they were not closed.
- The time on a 53 MB live heap. Live heaps were 41 to 44 MB. 53 MB was only measured in the test buffer.
- Times on an idle machine. The load average was 41 to 94 throughout, so idle times are likely lower.
- Windows and macOS. The code is Linux only.
