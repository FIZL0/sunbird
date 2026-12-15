# B118: look, panels, list_hold and big_server_hold wait for the title before the honeypot look

## What I did

- Task: vimcord-check's look, panels, list_hold and big_server_hold areas called `check_honeypot_moved` right after a fixed wait. Under load the window title could still name the place before, so a honeypot (#do-not-type) passed as safe. B117 fixed this for box and places.
- Fix: before each honeypot look, wait for the title to change with `check_honeypot_title_moved` (up to 5 s).
- Reproduced first. I added four cases to `scripts/dev-linux/check-honeypot-test.sh`: the same scripted moves as the existing look, panels, list_hold and big_server_hold cases, but with `TITLE_LAG=30`. Each title follows its move 3 s late, which is past the 1.5 s a step waits.
- On main's code (B118's test file, before any area change) the run ended "check-honeypot-test failed" with:
  - "FAIL look: Space ` back onto #do-not-type, titles 3 s late: never said #do-not-type is not safe"
  - "FAIL panels: [u, Space ` and Return onto #do-not-type, titles 3 s late: keys pressed in #do-not-type: [space i] [space n] [space p] [slash] [space s g] [space comma]"
  - "FAIL list_hold: a server and its j onto #do-not-type, titles 3 s late: never said #do-not-type is not safe"
  - "FAIL big_server_hold: the held k onto #do-not-type, titles 3 s late: keys pressed in #do-not-type: [i] [q]"
- The spec reviewer ran the new test file against main's scripts separately, and all four failed there too.
- Changes, by file:
  - `check-look.sh`: new `check_look_move`. It is `check_step` for a key that opens another place, and then it waits up to 5 s for the title to change. It is used for Space ` to the DMs, the J's to a DM, Space ` back to the server, g t and g T, and Space ` to the Friends page.
  - `check-look.sh`: the Friends page's Ctrl-o loop waits for the title after each Ctrl-o. So the loop's test and `check_look_walks`' `check_honeypot_leave` read the place now open.
  - `check-look.sh`: the K loop's "slow place" second look waits up to 5 s instead of 1 s.
  - `check-look.sh`: the J and Space ` waits were needed too. Under lag the J loop read the title before the DM opened and walked past it.
  - `check-panels.sh`: `panels_moved` takes the title before the key and waits for it to change first, or at once if it already has. Every caller passes it. `]u` and `[u` record the title before, and wait before `check_honeypot_leave`. With no unread channel, `]u` and `[u` each wait the full 5 s.
  - `check-list-hold.sh`: `check_open_server` waits for the title after each "1, j's, Return" before it reads it. The j in `check_list_hold_server` waits before its honeypot look.
  - `check-big-server-hold.sh`: each held key (j, k) records the title before the hold and waits for it to change before the honeypot look.
- After the fix, `sh scripts/dev-linux/check-honeypot-test.sh` prints ok for all 15 cases, including the four "titles 3 s late" ones, then "check-honeypot-test passed". `check-walk-step-test.sh` and `check-cursor-walk-test.sh` still pass. `sh -n` passes on the five files.

## Why B110's check missed it

- B110's check gave each area a case with #do-not-type next. Its stand-in showed the new place in the title the moment a key opened it.
- The lag (`TITLE_LAG`) came only with B117, and B117 used it for box and places only.
- So in the test the honeypot look always read the new title. Under load the real title comes seconds later.

## Findings

- The live run was not possible. B117 skipped a live vimcord-check run under heavy load, watching the box walk move on from #do-not-type. B118 skips it too. It needs this account's channels to put #do-not-type where a move lands, plus induced heavy load.
- B119's live list_hold run today (load 13 to 14 on 16 cores) stopped at g g in the DM list on the B115 panic. That was before list_hold's server steps, so it could not reach these steps either.
- The offline stand-in with a 3 s title lag covers the timing.

## Not verified

- The live run above.
- Only the held k has a lag case in big_server_hold. The held j's wait is the same code, but it is untested.
- A real hold can change the title several times. The wait catches only the first change after the hold started. A later change that is still late is not waited for.
- Under load, "title unchanged (no unread channel?)" from `check_title_note` can print before a late title change. Only the wording is off.
