# R27: the ring slot over a server's channel list, with a positive control

## Question

Where is the ring slot (the heap word behind the blue row ring) for a server's channel list? R24 saw the value 1 there,
and R26 diffed for it and found nothing. R27 first checks that the write-then-trigger test can find a known slot (the
DM list), then runs it on the channel list.

Result: found. The ring slot of the server channel list is the same u32 word as the DM list slot in this run. R26 and
R24 missed it. Why R26 missed it is not known. Research only, no product change.

## What I did

- Headless sway at 1280x800, `vimcord-check` with a temporary probe area (removed afterwards). Ring colour pixel
  (0,176,244). Tools are in `../2026-12-10-R21-ring-over-rows/tools` and `../2026-12-10-R24-ring-over-dm-rows/tools`,
  plus `tools/diff3.py` (the R24 `diff2.py` with a prefix and a word size of 4 or 8) and `tools/ring.py` (reports the
  y-range of ring pixels in a screenshot). `tools/area.sh.txt` is the probe setup.
- Positive control, DM list: 8 snapshots (about 628 MB each, 75 regions: [heap] and anonymous rw-p, regions over 600 MB
  skipped) at three positions (Friends, Message Requests, Nitro), two idle each, then Up, then Down+Up, as in R24.
  `diff3.py` with word size 4 gave 2,345 candidates, and 12 of them held 105, 106 and 107 (the same 12 words as R24).
- For each of the 12, with the ring on Message Requests (106), I wrote 108 (Shop), took a screenshot after 1 s with no
  trigger, then pressed Down and then Up and took another. No word moved the ring with no trigger. After Down+Up exactly
  one word moved it: [heap]+0xA0D22C (address 55ef4196822c, heap base 55ef40c7b000) put the ring on Shop (y 254-297
  against 174-217), and its value stayed 108. The other 11 did nothing. So the write-then-Down-Up trigger finds a real
  slot: 1 hit of 12, with the 11 misses being copies. The offsets differ by run: R21 0xe5522c, R24 0xBF58FC, this run
  0xA0D22C. R21 and this run share the low 12 bits (0x22c), probably by chance.
- Server channel list, same run: one server, reached with Escape, Ctrl+Alt+Down twice, then key 2. The ring was on the
  open channel row "bin". The slot word was not 1 here. It read 0x91.
- Walking Up and Down with the key, reading the word after each step (ring y in brackets): Events 0xa9 (141), Server
  Boosts 0xaa (175), category row 0xac (232), first channel 0xad (259), open channel 0x91 (293), next 0x9c (327), then
  0x9f (361), 0xa0 (395), 0xa1 (429), then collapsed categories 0xa2 (476), 0xa4 (516), 0xa6 (556). The value is a
  per-row id. It rises down the list for most rows but not for the open channel and the next row (0x91 and 0x9c sit
  below 0xad, which is above them). So it is neither 105 plus index nor the row position. Rows are 34 px apart. The ring
  stays on the top row at the top of the list and on the bottom row at the bottom.
- Hand-written values, each word restored or changed afterwards:
  - (a) Ring on the first channel (0xad). I wrote 0x9c with no trigger: nothing changed in 1.5 s. Down put the ring
    on the row after 0x9c (word 0x9f, ring at 361), as if it had moved down from the written row, though the ring had
    stood two rows above it. Up put it on the 0x9c row (327).
  - (b) Ring on the last row (0xa6). I wrote 0xa1 (the .png row): no change without a trigger. Down went to 0xa2 (476) and
    Up to 0xa1, with the ring at 429, a row the ring had not been next to.
  - (c) I wrote 0xa9 (Events), then Down and Up: the ring went to Events (141).
  - (d) I wrote 0x02, which is not a row's value, then Down and Up. The ring left the rows (a box at y 146-201 in the
    message pane) and the word read 0x1b8. An unknown value is not a row.
  - (e) After j (opens the next channel, the ring jumps to the composer, slot reads 1) I wrote 0x9c, the open row's
    value. The ring drew on that row at once, with no trigger, and left the composer. This matches the R24 DM result.
- Picture: `ring-only-channel-list.png` shows only the ring's pixels (chat and channel names blanked). Four panels: ring
  on the last row before the write of 0xa1; after the write of 0xa1, Down and Up (ring on the .png row); after j (ring on
  the composer); after j and the write of 0x9c (ring on the open row).

## Findings

- The write-then-Down-Up test finds a real slot in the DM list (1 of 12 candidates), so it is a valid trigger.
- In the server channel list the ring follows a per-row value, and writing a row's value moves the ring to that row.
  Only one word was tested this way in this run, so the channel list slot is the same word as the DM slot here.
- R26's miss is unexplained. Guesses only: writes in groups of 40 may have disturbed the slot, and its first tests used
  a pointer-nudge repaint that a client does not see.

## Not verified

- Other servers or a folder.
- Another run's offset. It changes per run, so a product still has no stable way to reach the slot.
- Windows and macOS.
- Whether rows keep the same value after the list reloads, or after the server is switched away and back.
- The 8-byte and large-word diff the brief mentioned. It was not needed once the slot was found, and was not run.
- Why R26 missed the slot.
- What writing 0x02 really did to the focus.
- The group-of-40 write hypothesis.

## Next ideas

- Find a path to the slot that survives a restart: the struct around it, or a pointer from the binary's data. This needs
  two runs.
- Check whether vimcord can set the ring through the key path instead of writing the word.
- Test row values after a server switch.

## Cleanup

- Heap snapshots (8 x 628 MB), full screenshots and the work folder were deleted, since they showed private chats.
  `ring-only-channel-list.png` keeps only the ring's pixels.
- The probe source line was removed from `vimcord-check.sh`, which matches main.
- Headless sway and Discord were ended. Another agent's Discord check was running when I started. I waited for it to
  end and did not touch it.
