# R19a1: redo the RovingState heap diff from a clean start

## Question

Can the RovingState heap diff be redone in Discord Phoenix 2.0.100825 from a start with no restored DM, over 3 ring
positions, with a hand-written word that makes the drawn row ring, checked by screenshot?

Result: partial. Ring moves over rows by `j` were not reached, so no slot is named. The product is unchanged.

## What I did

- Applied R17a's `probe-check-list-hold.patch` temporarily, trimmed so Discord starts and then waits. Reverted it
  afterwards.
- Ran it under a copy of R19's `launch.py` logic. The original is only in another worktree, uncommitted, and not on main.
- Waited for vimcord-check's lock, which another check held briefly.
- The restored channel was a server text channel (#common), not a DM, so there was no restored DM.
- Sent keys with `wtype` using the WTYPE_US prefix of `scripts/dev-linux/check-lib.sh`, and took `grim` screenshots.
- Read heap snapshots from `/proc/<pid>/mem` via the launcher (the ancestor of Discord): rw-p anonymous and [heap]
  regions below 600 MiB, about 626 MB per snapshot, 98 regions common to all snapshots.

## Findings

- Keys need the WTYPE_US prefix (`wtype -p Escape -p 1 ... -p Next`). Plain `wtype 1` put the characters into the
  message composer (it showed `1j`, and the status bar said NORMAL). This is the likely cause of the "composer swallows
  j and 2" in R19 and R19a. Their `wtype` use is not recorded, so this is inferred, not tested.
- With the prefix, `2` rings the open channel row in pane [2] in blue, and nothing reaches the composer.
- In the server channel list, each `j` opens the next channel (common, then info.pdf, then bin). The open-row highlight
  moves, and the blue ring moves to the message composer, not the row. So the ring does not move over rows with `j`.
  This is the B79 symptom in a server channel list, not only in the DM list.
- Down and Tab after `2` did not move the ring either. The screenshots were the same.
- Heap diff over 3 positions (info.pdf, bin, common; two idle snapshots each, 1 s apart): 70 32-bit words are stable per
  position and step by a constant (e.g. 0,1,2; 1,3,5; 5,3,1). After going back with `k k` to info.pdf, 58 of them
  returned to their first value, so they are positional. They cluster in 0x7fcb7a22e000-0x7fcb7a2b3000, plus a few at
  0x7fcbd00cedc8 and 0x7fcbd8074fa0. Heap addresses move per run. About 25 hold 0, 1, 2; the others hold 1,3,5, 5,3,1,
  2,1,0, 4,2,0, or 65536, 66048, 66560 (two words).
- Hand-written test: one word at a time, each of the 58 was written with its value at the third position (common; the
  positions count from 0: info.pdf, bin, common) while info.pdf was open, then written back
  (read/write via `/proc/pid/mem` works from the launcher).
  - Test 1: no change in a hash of the window screenshot after pointer moves (58 same). Weak: the ring was on the
    composer and on no row, so a word that picks the ringed row could change and the picture still look the same.
  - Test 2: after the write, `j` still opened #bin as normal (title checked), 58 same.
  - So none of the 58 changes `j`'s target. Whether any decides the drawn row ring is not settled. They are probably
    downstream counters, such as frame or list index tables. No slot address is named.
  - Not saved: the launcher copy (R19's `launch.py` logic, in R19's other worktree only) and the screenshots.
  - Writes were restored after each test.
- A try at an on-row and on-composer pair (R, C, R states on the same channel) failed. After `j` then `k` the screenshot
  showed the ring on the row again, so the two states looked the same. No diff was run on it.

## Not verified

- Which word is RovingState's active slot. None was found.
- A screenshot of a hand-written change that rings a drawn row. There was no slot, so none was made.
- The DM list. No DM was restored, but I did not open the DM list. The server channel list was used instead, so
  DM-list-specific ring code is untested.
- Whether the same 58 words apply in the DM list.
- Whether a plain `wtype` was what R19 and R19a used (inferred).

## Cleanup

- The probe patch was reverted, and `git status` is clean.
- The heap snapshots and screenshots were deleted. They show private chats, and none are committed.
- The headless sway and Discord were ended.
- The composer drafts typed by my first two wrong keys ("1j") were cleared before the run ended.
