# T31: ring-row writes with the page header at 0x4070

## Question

B84 made `ui.ring-row` accept the page header with PREV_INUSE clear (0x4070). Does a live Discord run write the slot
when the header reads 0x4070?

## Result

Yes, in run 3. The probe set the header to 0x4070 in the live process, then called `ring-row` on d2 (id 106). The
walk and the re-check both read 0x4070 (log line `re-check header Some(0x4070)`). The call returned Ok, and the slot
held 106. The ring stayed until a key was pressed. Then Down put slot 107 and the ring on d3's row, and 3 Up went back
to 104. This was 3 of 3 times, with no crash. The header was back at 0x4071 after each.

Runs 1 and 2 did not flip the header by themselves. They made 30 calls over the DM list and the channel list, 24 of
them after polling the header for 4 to 6 s. The header read 0x4071 at every poll and every call.

## What I did

- Ran `scripts/dev-linux.sh vimcord-check` with the same setup as T39 (headless sway, 1280x800, the Linux
  discord-phoenix build R28 measured, dev-fast loader from this branch plus the probe).
- The probe is the one in T39. Its `POST /probe/ring` route takes `wait_clear`. With `wait_clear=1`, it clears
  PREV_INUSE on the page header in memory for the call, then puts it back only if the header still reads what was
  written. With `wait_clear` above 1, it polls the header up to that many ms for bit 0 to read 0. The steps are in
  `../2026-12-11-T39-ring-row-channel-list/check-t31ring.sh.txt`, areas t31force and t31dm. The probe and the temporary
  `. check-t31ring.sh` line were reverted afterwards.
- Run 3 used VIMCORD_CHECK_AREAS="t31force". The DM list ids were d0 to d3 (104 to 107), with the ring on d0.
- Runs 1 and 2 (VIMCORD_CHECK_AREAS="t31chan t31dm") are in `../2026-12-11-T39-ring-row-channel-list/run1-output.txt`
  and `run2-output.txt`. Run 3 is in `run3-output.txt` here.
- Looked at the screenshots and deleted them (they show chats). Deleted the Discord logs.

## Tried and failed

- Waiting for a natural 0x4070 (runs 1 and 2, 30 calls with header polls): it never came, so run 3 set it by hand.

## Not verified

- A natural 0x4070 (glibc clearing PREV_INUSE by itself) at the moment of a call. Run 3 set the header by hand, so it
  shows that the call's live path accepts 0x4070, not that the natural flip happens during a call.
- The per-entry miss log in a live Discord log. No miss happened in any run, so the log never fired.
- Other Discord builds.

## Next

- None needed. B84's fix holds on the live path.
