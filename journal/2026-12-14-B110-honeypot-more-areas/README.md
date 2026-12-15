# B110: vimcord-check's look, panels, list_hold and big_server_hold check for a honeypot channel

B109 fixed the box and places areas. These four areas also open other channels and then press keys, so they could land in a server's honeypot channel such as #do-not-type, where sending a message gets the account banned. Fixed: each such move now runs the honeypot checks, and no key of these areas is pressed in a honeypot.

## What I did

- Split the steps into functions with no behaviour change, so the test can call them: check_look_walks (check-look.sh) and check_list_hold_server (check-list-hold.sh).
- check-look.sh: check_honeypot_leave at the start of look and look_zoom and at the end of check_look_walks. check_look_side_panels checks the server channel that Space ` went back to and each g t, and moves on with g t from a honeypot, so Space m is never pressed there.
- check-panels.sh: new panels_moved and panels_move. check_honeypot_moved runs after ]u, Space ` both ways, the channels-pane j and k, the folder setup's opens, Return on the ringed server row, the row-back Ctrl-o, and l. check_honeypot_leave runs after [u (before Space i), after Space ` back again (before the pane steps), after the folder Ctrl-o's (before Tab), and at the end of panels.
- check-list-hold.sh: check_honeypot_moved after the server opens. After j, a honeypot is left with check_honeypot_leave, and 2 picks the channels pane again before the jumps.
- check-big-server-hold.sh: check_honeypot_moved after the first channel, the single j and the held j. After the held k, a honeypot is left with check_honeypot_leave instead of the Escape step.
- check-honeypot-test.sh: the stand-in Discord learned panes. 1 and 2 pick a pane; j and k in the servers pane move the ring; j and k in the channels pane and Return or l in the servers pane open the next scripted place; ]u and [u open one too. Pane picks and ring moves in #do-not-type count only when no move away follows them.
- check-honeypot-test.sh: one case per area, each run in a subshell (they may exit). Then the next area's keys (i q Escape) are pressed where the area left Discord.

## Before (before the guard)

The test failed:

- `ok box: J onto #do-not-type`
- `ok places: J and Ctrl+I onto #do-not-type`
- ``FAIL look: Space ` back onto #do-not-type: keys pressed in #do-not-type: [space m] [space m] [i] [q]``
- ``FAIL panels: [u, Space ` and Return onto #do-not-type: keys pressed in #do-not-type: [space i] [space n] [space p] [slash] [space s] [g Escape] [space comma]``
- `FAIL list_hold: a server and its j onto #do-not-type: keys pressed in #do-not-type: [shift+g] [g g] [ctrl+d] [ctrl+u] [g g] [i] [q]`
- `FAIL big_server_hold: the held k onto #do-not-type: keys pressed in #do-not-type: [i] [q]`
- `check-honeypot-test failed`

## After (this branch)

The same test passes: all six cases print "ok", and the run ends with `check-honeypot-test passed`.

## Tried, and fixed on the way

- The first version of the stand-in read "Space s g" as "space s" then "g Escape". It now reads the three keys.

## Review (spec review subagent), fixed

- look's g T steps back got no check_honeypot_moved: added after each. The Friends page's Ctrl-o loop (up to 80 keys) is covered by the check_honeypot_leave at the end of check_look_walks instead, as only moves are pressed between.
- The passing panels case printed two FAIL lines (the stand-in had no Tab, Ctrl-h, Ctrl-l panes): the stand-in now models them, and they are gone.
- list_hold pressed 2 in a honeypot server channel before j moved on, with the message box possibly focused: it now runs check_honeypot_leave right after check_open_server.
- big_server_hold: check_big_pick now leaves out honeypot channels (name or topic) as the start and landing channel, and a first channel that still reads as a honeypot is left with check_honeypot_leave and fails the area before any key. New test case "big_server_hold: its first channel is #do-not-type"; its one FAIL line in the output is that intended failure.
- Final run: all seven cases ok, `check-honeypot-test passed` (after.txt).

## Not verified

- (Done after all) shellcheck through `uvx --from shellcheck-py shellcheck -x`: in the new lines only SC2329 (info) on the first check_big_pick stub of the test, which the first big_server_hold case does call before the second case redefines it. The other findings (CHECK_FAILED unused in the test, SC2089/SC2090 in check_look_palettes, SC2154 `released`) were there before this task.
- /bin/sh is bash on this machine, with no dash, so POSIX-only shells were not tested.
- No live vimcord-check run in headless Discord. The account would need a honeypot channel next to the places these areas move to. The offline test is the check here.
- The help text in vimcord-check.sh still names only box and places as checking each place. That file is outside this task's list.
