# B84: ring-row accepts the page header with either PREV_INUSE value

## Question

Why did `ui.ring-row` (chain A in `crates/runtime-desktop/src/ring_slot.rs`) miss with NoPage in R30's live run A,
when the page and the slot were right?

## Result

The page's malloc chunk header read 0x4070 instead of 0x4071 on some reads. The low bit is glibc's PREV_INUSE flag,
which follows the chunk before the page, so it flips as Discord allocates while the page stays put. The code compared
the header to exactly 0x4071, in `page_of` and in the re-check in `ring_row` right before the write. Both now mask the
three flag bits and compare to 0x4070. A miss now also logs where each array entry got, so a later miss says more.

## What I did

- Added `the_page_header_passes_with_its_flag_bits_either_way` to `crates/runtime-desktop/src/ring_slot_tests.rs`. It
  checks that headers 0x4070, 0x4071, 0x4072, 0x4074 and 0x4077 find the slot. Ran it on main's code first: it failed
  at 0x4070 with `Err(NoPage)`. The output is in `before.txt`.
- In `crates/runtime-desktop/src/ring_slot.rs`, replaced `PAGE_HEADER` (0x4071) with `PAGE_SIZE` 0x4070 and
  `HEADER_FLAGS` 7. `is_page_header(header)` masks the low three bits and compares to 0x4070. The walk and the re-check
  before the write both use it. Added `the_check_before_the_write_masks_the_flag_bits_too`.
- Split the walk into `entries` (reads the array) and `reach_of` (follows one entry). A public `reach(memory, base)`
  returns, for each array entry, a `Reach { y, z, page_pointer, header }` with the names R28 used: Y is the entry, Z the
  pointer at Y+5248, the page pointer at Z+6440, and the header 8 bytes before the page. It is None from the first step
  that could not be read or was not a pointer.
- On any chain A miss, `ring_row` logs one line per entry: `ring row: entry <i>: Y 0x…, Z 0x…|-, page pointer 0x…|-,
  header 0x…|-`. R30's probe printed only the one entry that reached a page. This shows where the others led.
  Added `reach_says_how_far_each_entry_got`, which checks the values and the line format.
- Spec review fix: the first version logged by calling `reach` again after the walk missed. That reads memory a
  second time, and since the header flips, it could show 0x4071 for a read that missed. `ring_row` now runs `reach`
  once and picks the slot from those values (`slot_of`), so the log shows the reads that missed. `reach` and `Reach`
  are private to the module, and `find_slot` (reach then `slot_of`) is now test-only.
- Changed the old `a_page_with_another_header_is_no_hit` test: 0x4070 moved out of its list of misses. 0x4078 and
  0x4060 were added as headers that must still miss, since they are other sizes.
- `cargo test -p phoenix-runtime-desktop ring_slot` passes with 9 tests (`after.txt`). Clippy on the crate is clean for
  `ring_slot`.

## Tried and failed

- rustfmt check. The repo's `rustfmt.toml` needs nightly rustfmt, which is not installed here. Stable rustfmt also
  wants to rewrite lines the file already had, so I matched the formatting by hand. The gate does not run fmt.

## Not verified

- A live Discord run where the header reads 0x4070 and the call now writes. R30 saw 0x4070 in one of three runs (run
  A), at chance moments, so a live run cannot be made to show it on demand. The fake-image tests cover both values.
- The per-entry miss log in a live Discord log. It fires only on a miss, for the same reason.

## Next

- Run the ring-row call on a live Discord when a miss happens again, and read the per-entry log for where the other
  entries led.
