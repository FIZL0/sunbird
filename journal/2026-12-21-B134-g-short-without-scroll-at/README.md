# B134: G in the DM list stopped short without scroll at

Task: vimcord's G in the DM list stopped short of the last DM on Discord 2.0.101321 (build ID
26e9f236452a9e7954f29fdb326c02c4d29ada31), in vimcord-check's step 'G in the DM list after the holds'.
The task blamed the fixed pace of the walk, used when ring_slot.rs has no Layout for the build.
Files: crates/sigs/src/locate/wheel.rs, crates/sigs/src/locate/wheel_tests.rs.

## Finding

The pace is not the cause. The first G in the same run walks at the same fixed pace (100 steps, 5809 ms) and
reaches the end.

The cause is ui.scroll-at. On that build it was off: "window dispatch: window input dispatch matched 0 times,
scroll-at is off". After the holds, the check wheels the row Discord rang last out of view. B79's fix scrolls the
DM list back with scroll-at before the focus jump. That was refused ("cannot scroll the channel list to its Top
for its ring: not-found-in-this-build"), so Discord's Tab skipped the list, as B79 found it does for a row that is not
drawn, and the 100 steps did not reach the end.

A new build can lack two things: a Layout for ring_slot.rs, and a scroll-at dispatch. Here they were separate.
The missing dispatch caused the short G; the missing Layout only sets the walk's pace.

## Why the locator missed

In 2.0.101321 the function is there (0x14166810, 17785 bytes; 0x13adfbc0 on g66c2368), but it:

- copies the input's pointer from rsi to rbx before it reads the tag,
- copies the tag before it subtracts 7,
- switches through a jump table before it loads the names' tables.

The locator only accepted a read through the argument register.

## The fix

- wheel.rs: a new tag_load follows register copies of the pointer and drops copies that are overwritten. dispatch
  and scroll_tag both use it.
- scroll_tag follows a copied tag, reads 44 instructions instead of 32, and takes the neighbouring pair of
  addresses that names a scroll.
- wheel_tests.rs: 5 tests: a head shaped like each build, an overwritten copy of the pointer and of the tag, and the
  tables loaded twice.
- press.rs, the file the task named, needed no change.

## Sigscan check

Before (main's locator, a9759619): 2.0.101321 MISS "window dispatch" and "scroll input tag"; 23 locators missed in
all.

After: 2.0.101321 ok 0x14166810 tag 0xf. The installed g66c2368 still ok 0x13adfbc0 tag 0xf.

## Live runs

Scratch copies of 2.0.101321 and of the data folder, `VIMCORD_CHECK_AREAS=list_hold`, load about 1 to 2, one run
each. The base was commit a9759619: main moved during the task, and its newer vimcord-check.sh was not used.

Before (main's locator): FAIL 'G in the DM list after the holds'. The wheel still scrolled the DM list (26522
pixels moved), with 5 "cannot scroll the channel list" lines.

After (the fix): that step passed. 35510 pixels changed, the wheel moved 0 pixels, Return opened the last DM, and
"ring scrolls of the DM list: 6 scrolled, 0 refused". Both walks still ran 100 steps at the fixed pace.

The after run then stopped at the server part, not at this bug. vimcord-check's honeypot guard reads a channel's
topic through Discord's command layer, which is not located on 2.0.101321, so it refuses to press keys in any
server channel. The guard was left as it is.

Temporary edits to scripts/dev-linux/vimcord-check.sh, not committed:

- stay on the Friends page Discord starts on, instead of Ctrl+K Return (which opened a server channel and was refused
  by the guard);
- a stand-in zenity that answers No to Sunbird's Patch Error prompt.

Tried and failed:

- First before run: the guard refused the channel. Its Return also answered Yes on the Patch Error prompt; the
  update check said it was already the latest release, and nothing was installed.
- Ctrl+K @ Return to open a DM: '@' alone lists nobody.
- Escape did not decline the prompt.

Cleanup: scratch copies, logs and screenshots were deleted at the end. Two screenshots were looked at shrunk and
blurred. None is committed.

## Why B82's check missed it

B82 fixed a different bug (G ringing the pane divider in a server's channel list). It ran list_hold on the installed
build, where scroll-at is not off, before the step 'after the holds' existed. B79 added that step later. B82 never
ran it on a build where a locator missed.

## Whole area with no Layout

The task's own check, on a build whose build ID has no Layout: the installed Discord (g66c2368) with its Layout
taken out of LAYOUTS for the run (put back after, not committed), the fix in, and vimcord-check.sh unedited.
Result: "vimcord-check passed: no panic, every key had its effect". Every walk logged "ring row: no layout for this
Discord build" and ran at the fixed pace (100 steps in 5810 to 5834 ms). 'G in the DM list after the holds': 35766
pixels changed, the wheel moved 0. The server's channel list passed too: G 62473 pixels, g g 27448, Ctrl-d and
Ctrl-u 4867. scroll-at was never off on this build, so this run shows that the fixed pace alone reaches the end,
not that the fix works; the pair on 2.0.101321 shows that.

## Review

Spec review: no defect on the two builds, and two weak spots in scroll_tag, both fixed: an overwritten copy of the
tag was still trusted, and tables loaded twice counted as two scrolls. This came after the live runs; sigscan gives
the same addresses and tag (0xf) on both builds since.

Known limit: on a build where the dispatch is not located at all, scroll-at stays off and G after a wheel can still
stop short. vimcord has no other way to draw the row again.

## Not verified


- The server channel list steps on 2.0.101321: the honeypot guard refuses keys there. Other areas were not tested on
  that build either.
- Runs under load. Each way was run once.
- Discord builds other than these two.
- Windows and macOS: they have no scroll-at.
- rustfmt: the nightly toolchain is not installed here, so the format was matched by hand.
