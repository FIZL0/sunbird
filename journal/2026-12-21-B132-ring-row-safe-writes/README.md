# B132: ring-row refuses keys and builds it cannot place

Task: ui.ring-row can write into the wrong part of Discord's memory (audit A2).
Files: crates/runtime-desktop/src/ring_slot.rs, ring_slot_tests.rs, and the doc comments in wit/ui.wit.

## Why B108's check missed it

B108's check ran 3 starts of the one installed (known) build and asked only that the page is found and that
ringed_row reads a key. It never ran on an unknown build, never called ring_row with a bad key, and never looked at
what a wrong match would do. The fallback to every known layout on an unknown build came later, with B124, whose own
test asserted that fallback as wanted.

## Before (main's code)

Main's logic, with only the write step split out as `put_key` so a test can reach it. The new tests were run and
failed on main's behaviour:

    test result: FAILED. 24 passed; 4 failed

The four:

- a_key_no_row_can_have_is_invalid: panicked on key 0xa000010000, kind 0x10000: not Invalid.
- only_a_row_key_on_a_known_build_is_written: "None wrote to the page". A real write went into a look-alike page in
  the test process's own memory, with no build ID.
- the_build_id_picks_the_layout: an unknown build got both layouts.
- an_unknown_build_finds_no_page_even_where_one_looks_right: failed.

## The fix

- ring_row refuses with invalid any key failing looks_like_key (kind at most 0xffff, id 1 to 0xfffff), before it
  looks for the slot.
- layouts_for gives an unknown build no layout. live_slot then logs "ring row: no layout for this Discord build
  (<build ID>)" and returns failed without reading the heap.
- ringed_row uses the same lookup, so it fails there too, as wit/ui.wit says.
- The wit comments now say "builds" (two are measured) and describe the wider invalid.

## After

Same command: `cargo test --locked -p phoenix-runtime-desktop ring_slot`: 28 passed, 0 failed. Known builds still
find their page, and the write test writes the key on 2.0.1's layout. clippy reports nothing in the ring_slot files.

Effect to know: this machine's Discord has an update staged, 2.0.101321, build ID
26e9f236452a9e7954f29fdb326c02c4d29ada31, which has no layout. Once it runs, ringed-row and ring-row give failed, and
vimcord walks the lists at its fixed pace until T69 measures that build. vimcord on main calls only ringed_row, not
ring_row.

## Live runs

Command as in B124: `VIMCORD_CHECK_AREAS=list_hold`, with DISCORD_APP and LIBDISCORD_DATA_DIR set (a copy of the data
folder), then `sh scripts/dev-linux.sh vimcord-check`. One run each, headless, load about 2.

Before (main's ring_slot.rs, Discord 2.0.101321, build not in the known layouts): the heap scan answered ManyPages,
then NoPage. In between, 6 times, it logged "the heap scan found the page at 0x55ad187cf630". That chunk passed the
check on some reads and failed it on most (75 reads failed in one walk). The ring "stayed on one row" with 0 batches
moving it, so it reads as a look-alike and not the ring page; its contents were not examined. A ring_row call at those
moments would have written there. No such call was made: vimcord only reads. This is the bug shown failing on main in
real Discord.

After (this branch, 2.0.101321): 4 lines "ring row: no layout for this Discord build
(26e9f236452a9e7954f29fdb326c02c4d29ada31)", no heap scan line, no page found. The walks ran at the fixed pace.

Both runs on 2.0.101321 ended in the same failure, "G in the DM list after the holds": the ring was not on its end row
(22725 pixels of scroll left on this branch, 26494 on main). So this change did not cause it. Filed as
B134.

After (this branch, installed build d63169ef…): "vimcord-check passed: no panic, every key had its effect", 7
ring-paced walks with 0 reads failed, no miss line.

Cleanup: the data-folder copies and screenshots were deleted; the screenshots were not opened.

## Not verified

- A ring_row write inside live Discord: no plugin calls it, and the write is tested only in the test process's own
  memory.
- 2.0.1 (gd033504) was not started live; only its layout was tested.
- rustfmt: not run. No nightly toolchain here has rustfmt; the style was matched by hand.
