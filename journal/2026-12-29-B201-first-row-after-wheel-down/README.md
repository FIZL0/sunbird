# B201: j and k after a wheel down pass over a first row cut off at the top

## Result

In work. The fix is in (nearest_inside in cursor_steps.rs, with host tests); one question is open, see "Open".

## Before the fix

main's plugin code plus the new look mc_wheel_down_jk, Linux, Microcord guest: `check-microcord.sh mc_wheel` FAILS on main.
"FAIL: j after wheel down 5 put the cursor where 13 px of its bar show", 2 of 2 tries at 5 notches; 48 px after 3 and 43 after 8.
k showed 48 px in all 6 tries before the fix too.
The same run had one other miss: Ctrl-f, press 2, 0 px, not seen in the two later runs.

## After

- Run 1: j 6 of 6 at 48 px, k 5 of 6; the sixth k, 0 px, and 3 later k looks failed around Discord stalls of 12.6, 9.2 and 6.7 s.
- Run 2: 0 of 12 looks after j and k on a hidden row (47 or 48 px), 0 of 11 after a wheel up and k.
- 237 host tests pass.

- Run 3: stopped for low memory before the new looks; until then one miss, L after wheel up 8, 0 px. L does not use the changed code.

## gg at the top, seen in runs 1 and 2: not this fix

In both, "gg, Ctrl-u, Ctrl-e, then j" at #tall's top, try 1, was 24 messages up, not 28; the run before the fix had it right.
Compared on the old and the new cursor_steps.rs, taking turns:

- That sequence alone, 12 tries a run, 2 runs each: 24 of 24 right on both.
- The steps before it too (#tall, first keys, d), 3 runs each, with a temporary trace in cursor.rs: all pass on both. The trace shows that the wait after j and k (`landing`) and `Then::Stay`, the ways to the changed line, ran 0 times in all six. The old and new traces are the same up to that gg.
- The first look after that gg found the list 1 or 2 messages short in 3 of 3 new runs and 0 of 3 old ones, and the next look put it right. As the changed line had not run, this is not from the fix; why it split so is not known.

So gg can still stop short, as B200's journal leaves open. That the misses in runs 1 and 2 are this is likely, not seen in a trace.

## Open

A full mc_wheel run on the final code that passes.
