# B109: vimcord-check checks each place it moves to for a honeypot channel

B106 only checked the channel the first Ctrl+K Return opened. The box area's walk to a place with a message box (Space backtick, then J up to 9 times) and the places area (J, K, gt, gT, Ctrl-o, Ctrl-i) open other channels afterwards and could land in a server's honeypot channel such as #do-not-type, where box's probe types `i q` and the next area presses its keys. Fixed: each such move now runs B106's honeypot test.

## What I did

- check-honeypot.sh: new check_honeypot_moved. It runs check_honeypot_open on the place now open. When that place is a honeypot, it prints "this channel is not safe to press keys in: <why>; moving on" and returns 0.
- check-box.sh check_box_place: before each `i q` probe, check_honeypot_moved runs. A honeypot counts as a place with no message box, so the walk presses its next move key (J) instead of `i q`.
- check-places.sh: each move but the last goes through the new check_places_move (check_title_changes, then check_honeypot_moved, which only says so; the next step is a move key away). After the last move (Ctrl-i) it runs check_honeypot_leave, so the next area never starts in a honeypot.
- vimcord-check.sh help text says the box walk and places check each place.
- New offline test scripts/dev-linux/check-honeypot-test.sh (run: `sh scripts/dev-linux/check-honeypot-test.sh`). It sources check-lib, check-box, check-places and check-honeypot with stand-ins for wtype, the window title, screenshots and the debug shell. Each move key opens the next title of a scripted list.
  - Box case: #rules (no box), Space backtick to Friends (no box), J onto #do-not-type, J onto #general.
  - Places case: J onto #do-not-type, then Ctrl-i ends on it, then the next area's `i q Escape`.
  - It fails when any key but a move key or the quick switcher's is pressed while #do-not-type is open.
- Filed B110 for the other areas that also move (look, panels, list_hold, big_server_hold).

## Before (main)

The test on main's scripts failed:

- `FAIL box: J onto #do-not-type: keys pressed in #do-not-type: [i] [q] [ctrl+a] [BackSpace]`. Box typed into #do-not-type and settled there as "it has one".
- `FAIL places: J and Ctrl+I onto #do-not-type: keys pressed in #do-not-type: [i] [q]`. Places left Discord in #do-not-type, and the next area's `i q` landed there.

## After (this branch)

The same test passed:

- `ok box: J onto #do-not-type`, after "this channel is not safe to press keys in: its name reads like a channel where sending a message gets the account banned (do-not-type, honeypot); moving on" and "not probed; trying the next place". Box then went on to the next place, which has a box.
- `ok places: J and Ctrl+I onto #do-not-type`, after "the open channel is not safe to press keys in: ...; opening another one". The check then pressed Ctrl+K and opened a channel that is no honeypot.
- `check-honeypot-test passed`.
- sh -n passes on all changed scripts.

## Review

- Fixed: after skipping a honeypot the walk also said "no message box"; it now says "not probed".
- Kept, though not in the brief's file list: the offline test (the bug's before/after check) and one help-text sentence in vimcord-check.sh.
- Known: when the debug shell cannot read a topic, every server channel counts as a honeypot and the walk skips it; each skip prints why ("its topic could not be read ..."), so the cause shows in the log.

## Not verified

- The brief's live check (`VIMCORD_CHECK_AREAS=box sh scripts/dev-linux.sh vimcord-check` with #do-not-type next in J order) was not run. Reason: a before-run on main would type `i q` into the real honeypot's message box, and Discord sends a typing event to the server, which could trigger the ban. Also, box's walk only presses J when the first place has no message box, and whether the account has such a place right before #do-not-type is not known. The offline test replays the same shell functions instead.
- check_honeypot_open's topic lookup is stubbed to "safe" in the test. The live lookup is B106's and unchanged.
- shellcheck is not installed on this machine, so the scripts were not linted.
- Moving on from a honeypot still presses move keys there (J, K, gt, Ctrl+K). These change channels and type nothing, as B106's leave presses Escape and Ctrl+K.
