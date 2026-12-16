# T104: the both-missed line in a live start

## Question

T97 did not see the both-missed log line live. It needed a start where chain A misses and the heap scan
misses too. This task runs the check to see that line live.

The line is in live_slot in crates/runtime-desktop/src/ring_slot.rs:

- "ring row: chain A missed (<why>), and so did the heap scan (<why>) over N MB in T ms"

No code change landed for this task.

## Result

The line was seen live, but only in a forced start. No natural start gave it.

In the forced start all 6 walks logged the line in Discord. Verbatim, first walk:

`ring row: chain A missed (NoArray), and so did the heap scan (NoPage) over 46 MB in 10.3 ms`

The six walks, in order: 46 MB in 10.3 ms, 46 MB in 9.8 ms, 48 MB in 14.9 ms, 56 MB in 11.9 ms,
57 MB in 12.4 ms, 58 MB in 12.1 ms.

A full scan that finds nothing costs about as much as one that finds the page: 0.21 to 0.31 ms per MB, or
10 to 15 ms per scan (the found scans in starts 2 and 7 were 0.21 ms per MB). The heap grew from 46 MB to 58 MB during the start.

vimcord-check still passed with both paths missing. The servers-pane steps do not use this ring read. The
DM-list step "g g in the DM list: the ring goes to Friends" is marked (unchecked) in list_hold, so the check
did not catch the refused call. There was no panic.

## What I did

- Ran the check one start at a time:
  `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check release`
- Used tools/starts.sh in this journal folder. It runs starts in turn, keeps each start's log and the runtime
  lines, and stops at the first start whose log has the both-missed line.
- For the forced start, made a temporary edit in live_slot. It was never committed and was reverted afterwards.
  The edit passed base 0, so chain A reads fail with NoArray. It also passed layouts with page_size + 0x10, so
  the full [heap] scan finds no page and gives NoPage. `git status` was clean after the revert.

## Starts

- Natural starts 1 to 8: all 8 passed ("no panic, every key had its effect"). Each ran 6 walks at load 0.8 to 2.2.
- Chain A missed in 2 of 8 starts (starts 2 and 7). Both were NoPage, and the heap scan found the page both times:
  - start 2: `ring row: chain A missed (NoPage); the heap scan found the page at 0x55a72c52caf0 over 52 MB in 11.2 ms`
  - start 7: `ring row: chain A missed (NoPage); the heap scan found the page at 0x55a46280f9c0 over 42 MB in 8.8 ms`
- Those two lines are about 0.21 ms per MB. T97 had 45 MB in 9.9 ms, about 0.22 ms per MB, so they agree.
- No natural start had both paths miss.
- Forced start 101 (`starts.sh 101 101`, numbered apart from the natural starts): the both-missed line, six
  times, as in Result.

Across B108, T90, T97 and T104, the heap scan has never missed after a chain A miss. A natural both-missed
start may never come.

## Cleanup

- Deleted the scratch run folders. Their logs hold private chats.
- My checks' own Discord exited. A discord-phoenix process was running afterwards that I did not start, so I
  left it alone.
- The temporary live_slot edit was reverted. Nothing was committed.

## Not verified

- A natural both-missed start. None happened in 8 starts. Only the forced start showed the line live.
- Whether a real both-missed start gives the same reasons as the forced one. NoArray and NoPage are what the
  forced edit produces.
- Windows and macOS. The code is Linux only.
