# F51: count control for the ring slot's group of 40, and which single word crashes it

## Question

R48: the channel list ring slot written inside R26's group of 40 exited or aborted Discord in 2 of 3 starts; R51's
bisect could not narrow it. F51: a count control (the slot alone written 20 times, then the group without the slot
20 times, in one start) to tell a crash per write count from a crash per word. Also: which single word crashes the
group.

Research only, no product change.

## Result

1. **Count control: the crash is per word, not per write count.**
   - Start 4: the slot alone written 20 times: all 20 survived. Each write moved the ring to the p2 row (y 341), the
     slot read 0xa4, and each reset put it back (y 307, slot 0x9c). Then the group without the slot (39 words): Discord
     aborted on the very first write, after Down, with glibc "malloc(): smallbin double linked list corrupted" (SIGABRT).
   - Start 6: the slot plus its 2 twins (the words at 4 mod 8 that are not pointer halves) written 20 times: all 20
     survived. Each moved the ring to the p2 row (y 454) and reset back.
   - So the slot's write count does not crash Discord. What crashes it is what is written. The group without the slot
     ran 1 of its planned 20 times: its first write ended the start, which already answers the control.
2. **No one word for every start, but the crashing words are other state.** The group's other words are memory that
   also changed between the snapshots, and writing it breaks what owns it:
   - gpui text layout offsets (shown alone): start 6, 8-aligned word 4 (0x4b -> 0x4a, one of 16 copies at a 0x50
     stride) written alone made gpui panic "text_system/line_layout.rs:579:13: range start index 75 out of range" on
     the next Down. 75 is that word's value: a text layout offset, not ring state. (R51's start 2 crash was also a gpui
     range index panic, in window.rs; same family by its message, not checked further.)
   - glibc malloc bookkeeping (from the abort messages, not shown word by word): start 4's group without the slot
     aborted with "malloc(): smallbin double linked list corrupted", start 5's non-pointer words with "corrupted size
     vs. prev_size"; start 5's words included 0x30 -> 0x0 at an address 8 mod 16, where glibc keeps a chunk's size.
   - pointer upper halves (0x55xx, 0x7fxx at 4 mod 8) are most of some groups, but start 8 wrote each of its 16
     alone (and restored it): all 16 survived. So they are not shown to crash Discord on their own; they may only
     matter in a group, or not at all.
   Whether a word crashes depends on whether Discord uses that memory before the restore. That is why R51's bisect did
   not repeat.
3. **The group's makeup.** Counts by `setf51.py count`'s rule (a word at 4 mod 8 whose p1 or p2 value is in
   0x5500..0x7fff), except start 4's, which is by eye from `halves.py`'s listing with the same rule (`halves.py`'s own
   stricter test, the 8-byte word read as an address inside a snapshot region, marks fewer). Start 4 (set 230 words, slot in group 0): 29 of the group's 40 words were pointer upper
   halves; the other 11 were the slot, 7 "twins" with the slot's exact values (0x9c -> 0xa4) and 3 small counters. Pointer halves pass R26's filter because the upper half of an address is under 65536, and it
   changes when that memory is freed and reused between the snapshots. Start 5 (set 974 words, slot in group 1): the
   group had 15 pointer halves; the probe wrote the slot plus the 24 words that were not pointer halves, and
   Discord aborted on the first write (after Up). Start 6 (set 16,116 words, 403 groups, slot in group 1): 1 pointer
   half, 36 words at 8-aligned addresses, 2 twins of the slot.
4. **Filter idea** (beyond the brief, for the next task). Dropping pointer halves (4 mod 8, value 0x5500..0x7fff at p1 or p2) and the 8-aligned words left
   the slot plus its 2 twins in start 6's group (start 5's would keep one more word, 0x355 -> 0x426; not run). In
   start 6 that group moved the ring 20 times out of 20 and never crashed.
   Over the whole set, about 1 in 7 words (2,437 of 16,346, starts 4 and 6 together) is at 4 mod 8 and not a pointer
   half.
5. **Next idea.** Rerun R26's group search with that filter (words at 4 mod 8, no pointer halves) over the whole set, to
   see whether the trigger finds the slot's group without a crash.

Start 1-3 notes: the probe stopped at p0a in starts 1 to 3. Chain A named no page: 3 entries reached a page pointer but
the pointers were not pages yet (the channel list page did not exist before the first Down). Fix: the probe now
snapshots at p0 anyway (the slot address comes from p1d) and retries the chain 5 times, 2 s apart. Start 4 onward ran.

## What I did

- As R51: Discord Phoenix signed in on this computer, headless sway, `vimcord-check`, R30's `launcher.py`. The probe
  `tools/check-f51.sh` takes an explicit plan `F51_PLAN` of tokens o, n, g, sI, c, pI, f, aI (eight snapshots p0a..p1d,
  R26's small-word set rebuilt each start, then write tests: write p2 values, Down, Up, read ring y and slot, write p1
  values back, Down, Up, reset the ring). It was sourced through a temporary line in
  `scripts/dev-linux/vimcord-check.sh`, reverted afterwards.
- `tools/setf51.py` writes modes clean, ptr:I, safe, al8:I and count over R51's `set.txt`. `tools/halves.py` says which
  set words are pointer upper halves, from the p1a and p2a snapshots. R51's `set51.py` and R30's `launcher.py`,
  `ctl.py`, `ring.py` were reused unchanged.
- Launched as: `R30_AREA=f51 F51_PLAN="..." python3 journal/2026-12-10-R30-ring-row-miss/tools/launcher.py <work dir> <repo>`.
- Eight starts: 1 to 3 stopped at p0a (see above), 4 (slot alone 20 times, then group without the slot), 5 (slot plus
  24 non-pointer words, crash on the first write), 6 (slot plus twins 20 times, then each 8-aligned word alone),
  7 (chain A named no page even at p1; a page pointer read as garbage), 8 (after the spec review: set 826 words, slot
  in group 1 with 16 pointer halves; each pointer half alone, written and restored: 16 of 16 survived, ring never moved).
- Start 8 oddity: the slot read its p2 value (0x89) from the second test on while the ring stayed on the p1 row (y 354),
  though only pointer halves were written; like R51's start 5 (slot 0xa), not explained.

## Not verified

- The single-word tests stop at the first crash (a crash ends the start), so in start 6 the 8-aligned words after the
  5th were not run, and no malloc chunk-size word was written alone in any start: that kind is named from glibc's
  abort messages only.
- Which words of start 4's group without the slot caused its abort: not narrowed (start 8 then showed pointer halves
  alone survive, in another start's group).
- The filter rule (4 mod 8, no pointer halves) comes from the groups of 2 starts. It was not run over a whole set with
  R26's trigger.
- Whether the twins are copies of the ring's row index in other views (they move with the slot): not looked at.
- Logs were not kept (they may hold window titles). The numbers above come from the probe's own lines, copied during the
  run.
- Windows and macOS; other servers.

## Cleanup

- Heap snapshots, set files, logs and screenshots in the work dirs (session scratchpad) were deleted. The temporary
  source line in `scripts/dev-linux/vimcord-check.sh` was removed; its `git diff` is empty. No Discord left running.
