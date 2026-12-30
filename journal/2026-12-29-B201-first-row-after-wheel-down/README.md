# B201: j and k after a wheel down pass over a first row cut off at the top

## Result

Fixed on Linux. nearest_inside (plugins/vimcord/src/cursor_steps.rs) takes the second row drawn for a message cursor above the screen where three or more rows are drawn, as top_row does. The check is mc_wheel_down_jk in scripts/microcord/wheel.sh.

## Before the fix

main's plugin code plus the new look mc_wheel_down_jk, Linux, Microcord guest: `check-microcord.sh mc_wheel` FAILS on main.
"FAIL: j after wheel down 5 put the cursor where 13 px of its bar show", 2 of 2 tries at 5 notches; 48 px after 3 and 43 after 8.
The final version of the look (with the stall repeat) was also run alone on main's cursor_steps.rs: FAILS, "FAIL: j after wheel down 5 put the cursor where 13 px of its bar show", 2 of 2 at 5 notches, 2 of 12 looks.
k showed 48 px in all 6 tries before the fix too, so the k looks guard, they do not prove the fix. The task saw 13 px after 3 notches; the look here failed at 5.
The same run had one other miss: Ctrl-f, press 2, 0 px, not seen in the two later runs.

## Fix

nearest_inside (plugins/vimcord/src/cursor_steps.rs) takes the second row drawn for a message cursor above the screen where three or more rows are drawn, as top_row does. Where two rows are drawn, the first keeps the message cursor, as for top_row (host test only).

## After

- Run 1: j 6 of 6 at 48 px, k 5 of 6; the sixth k, 0 px, and 3 later k looks failed around Discord stalls of 12.6, 9.2 and 6.7 s.
- Run 2: 0 of 12 looks after j and k on a hidden row (47 or 48 px), 0 of 11 after a wheel up and k.
- 237 host tests pass.
- Run 3: stopped for low memory before the new looks; until then one miss, L after wheel up 8, 0 px. L does not use the changed code.
- Run 4 failed: j after wheel down 8, 0 px. Discord's main thread stalled 12.3 s until 23:10:34.5 and took all the keys and the wheel at once, picture at 23:10:35. So the look now repeats a try (3 at most) when the log shows "main thread stall ended" during it.
- Run 5 failed: "#tall did not open" in the B199 step, unchanged by this task, at machine load 48 with Discord stalls of 3 to 4.5 s near. That the stalls caused it is likely, not proved.
- Final code: the look alone PASS, 12 of 12 at 48 px. Then full mc_wheel PASS: 0 hidden of 22 (L, u, Ctrl-u), 4 (#tall), 6 (first keys), 15 (d, Ctrl-d, Ctrl-f), 12 (j, k), 11 (wheel up, k), and the oldest message kept the message cursor 3 of 3.

## Trade-offs

- Where the first row did show whole, j or k lands one row lower.

## gg at the top, seen in runs 1 and 2: not this fix

In both, "gg, Ctrl-u, Ctrl-e, then j" at #tall's top, try 1, was 24 messages up, not 28; the run before the fix had it right.
Compared on the old and the new cursor_steps.rs, taking turns:

- That sequence alone, 12 tries a run, 2 runs each: 24 of 24 right on both.
- The steps before it too (#tall, first keys, d), 3 runs each, with a temporary trace in cursor.rs: all pass on both. The trace shows that the wait after j and k (`landing`) and `Then::Stay`, the ways to the changed line, ran 0 times in all six. The old and new traces are the same up to that gg.
- The first look after that gg found the list 1 or 2 messages short in 3 of 3 new runs and 0 of 3 old ones, and the next look put it right. As the changed line had not run, this is not from the fix; why it split so is not known.

So gg can still stop short, as B200's journal leaves open. That the misses in runs 1 and 2 are this is likely, not seen in a trace.

## Not verified

- Windows and macOS: the same plugin code, not run there.
- A real mouse.
- Two tall rows after a wheel down on the real client (host test only).
- The cause of the gg misses in runs 1 and 2.
- The Ctrl-f 0 px miss in the before run and the L 0 px miss in run 3: each once, cause not looked into.
- rustfmt and shellcheck not run.
