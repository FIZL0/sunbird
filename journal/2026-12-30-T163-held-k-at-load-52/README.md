# T163: a held k with the whole machine at a load of about 52 (the check B111 skipped)

## Result

Check run, no product change. In the 5 runs with the load held at about 52, a held k moved 77 to 127 messages in 2 s, always over the 60 wanted. A held j moved 117 to 126. None skipped. The cursor bar was there every time, so no FAIL about it. mc_hold as a whole: 3 of 5 PASS. The 2 FAILs are short stand-stills of the k: 406 ms (also 46 of 72 key repeats) and 101 ms against a limit of 100.

For comparison, T57 saw 32 and 41 messages at load about 52, with the bar gone after the hold (journal 2026-12-14-B101-held-k-under-load). Since then B101, B111, B189, B189a and B189a1 landed. T57's runs used the person's account, these use Microcord, so the two are not a strict before/after.

## How

`scripts/dev-linux/check-microcord.sh mc_hold`, not pinned, on 16 cores, main's code at be5720b1.

A throwaway script (not in the repo) kept the count of running processes (procs_running in /proc/stat, averaged over 1 s) near 52. It paused and resumed busy loops as other work came and went. It started the check once the one-minute load was within 4 of 52 for 5 s, or after 240 s.

## Why this was allowed

B111 skipped this check so as not to slow other agents. Each agent slot has its own CPU group with idle weight (cpu.idle 1). The loops ran in this slot's group, so they could take at most one busy slot's share, like a test gate.

The effect on the other agents' checks was not measured. The load also makes it harder for Discord than load from other slots would, as Discord shares its group with the loops. That is inferred from the group settings, not measured.

## Runs

| Run | Load at k hold | k | j | Result |
|---|---|---|---|---|
| no added load | 6.9 | 127 | 130 | PASS |
| steady 1 | 70.8 | 119 | 117 | PASS |
| steady 2 | 57.2 | 77 (406 ms stand-still) | 124 | FAIL |
| steady 3 | 53.3 | 127 | 126 | PASS |
| steady 4 | 52.6 | 116 (101 ms stand-still) | 123 | FAIL |
| steady 5 | 53.7 | 112 | 126 | PASS |

In steady 1 the one-minute load climbed to 71 to 73 although about 52 processes were running by count. Why was not looked into.

First tries, with a fixed number of loops. These were not steady, so they are not counted above:

- 47 loops, load 70.9 as other agents' builds came on top: k 118; j 42 with a 687 ms stand-still, FAIL (the only hold under 60).
- 1 loop, by a mistake in the script that subtracted the last run's load; load 22.4: k 130, j 130, PASS.
- 31 loops, load 43.5: k 109, j 110, PASS.

## Not verified

- The person's own account (cursor_walk). Discord cannot sign in on this machine until they log out and back in (T142; not retried here).
- The cause of the two stand-stills is not traced. B189 found that Discord gets no processor time for 200 to 700 ms at a stretch under load, which may be the same.
- Whether the other agents' checks ran slower meanwhile.
