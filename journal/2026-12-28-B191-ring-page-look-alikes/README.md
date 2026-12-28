# B191: vimcord's watch of the reaction picker no longer goes blind when other heap data looks like Discord's ring page

2026-12-28, on branch task/B191.

## Result

Fixed, in crates/runtime-desktop/src/ring_slot.rs only. picker_watch.rs and press.rs needed no change: once ringed-row reads, the watch works.

Cause: the look-alike is not a malloc chunk at all. It is a word 0x4071 inside other data (in the first run caught, b1-3, what follows it reads like graphics floats), at a 16-aligned address. The changing data where the slot would be at times reads like a row key. If it is there at the first scan, before the page was found and kept, the scan has two pages and gives ManyPages. The signature does not help: the real page had none in any of the 59 first diagnostic starts on this build. Once the page was found it is kept, so later look-alikes do no harm. That is why it is rare.

## Correction of the task

The failing T151 run (q1) ran the installed build g66c2368 (build ID d63169ef...), as its log says, not 2.0.101321.

## Why B187's check missed it

B187's host test is about the call that opens the picker giving up while its act ran. It never reads the ring slot. B187's live mc_react only fails in a start where chain A misses and a look-alike is there at the first scan. (B101's check, cursor_walk, never presses +, as B187's journal says.)

## Before (the check failing on main's code)

- T151's q1 log, main's code untouched: 130 lines ManyPages, mc_react FAIL.
- Live reproduction: main's ring_slot.rs with two temporary changes that make the rare start common: chain A forced to miss, and the found page not kept (so every read scans). `scripts/dev-linux/check-microcord.sh mc_react`, 20 runs, 5 at a time: look-alikes in 7 runs. Run fold3-2 FAIL with 300 ManyPages lines: "the status bar is not back as before + after the click: vimcord still in the picker's typing mode (B184)", and the same "after a click outside the picker". As reported.
- Host tests on main's ring_slot.rs: a_look_alike_inside_another_chunk_is_not_the_page (then named a_look_alike_with_no_chunk_after_it_is_not_the_page) FAILED with left: Err(ManyPages). The freed-page lines added to a_kept_page_is_used_only_while_it_checks_out FAILED too.

## The fix

Two stricter checks on a page, used by the scan and by the check of the kept page:

- The word where the next chunk's header would be must be a header after a chunk in use: PREV_INUSE set, no other low bit, size 0x20 to 1 GB. This also drops a freed ring page.
- A row key's kind must be odd. All 823 reads of the real page in the 59 starts had an odd kind, as did the kinds in older journals. It is a rule, not luck: the key is GPUI's FocusId, a slotmap key (Discord's binary links slotmap 1.1.1), and a slot in use has an odd version. Half a pointer reads as kind 0. ring_row therefore now refuses an even kind as invalid.

The first check alone let 1 of 45 look-alike reads through (key 0x55a1_0000_0000, next 0x21). The second drops it.

## After

- The fixed code with the same two temporary changes, 20 runs beside the 20 above: all PASS, no ManyPages line. In 12 of them the old rule would have seen several pages (in fnew4-5 in 97 of the 99 states logged), counted by a temporary log line.
- The branch's code with nothing temporary, 8 runs: all PASS.
- The 34 ring_slot host tests pass.

## Spec review

Nothing missing. It doubted the odd-kind rule as only observed: the slotmap reason above was looked up and put in the code, and a host test now checks that ring_row refuses an even kind. It noted that two real chunks of the page's size, both with a key and neither signed, still give ManyPages: none was seen, and refusing is the safe answer as ring_row writes there.

## Left over

Seen once, in one state of the 40 runs: a look-alike passed both new checks (old-code run fold4-5: key 0x3f_0000_0345, next 0x101). That whole start had only 3 ManyPages lines, so it would cost 3 reads at most; the watch reads again 100 ms later. Not chosen: picking the page whose key changes with the focus. It needs reads on both sides of a focus change, and the key the message box had before + would be missed.

## Discord 2.0.101652

In 4 starts the scan found the page with the new checks. mc_react fails there for another reason: the picker does not open ("at_point ran, but the picker did not open"). Filed as B192.

## Not verified

- The new checks on 2.0.101321 and 2.0.1 live (those builds are not installed here). Host tests only.
- That B187's one failure was this: its log is gone.
- mc_react on 2.0.101652 (the picker does not open there).
- A natural start, with nothing forced, that had ManyPages before and passes now: the 8 clean runs were not logged for look-alikes.
- rustfmt was not run: the nightly toolchain here has no rustfmt. Style matched by hand.
