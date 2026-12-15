# T88: the long channel's retry, run live

Task: B104 left unverified the retry when the quick switcher opens another channel (live runs always opened on the first try).

What changed:
- scripts/dev-linux/check-cursor-walk.sh: new `check_walk_decoy_pick` (picks, through the debug shell, a text channel other than the long one, found once, not fuzzy-inside another name nor the long name); `check_walk_switch_to` takes an optional 4th argument typed instead of the name; `check_walk_open_long` with `CHECK_WALK_LOSE_FIRST=1` types the decoy's name on try 1 and prints "CHECK_WALK_LOSE_FIRST: the first try types #<decoy>" (or says no decoy was found and runs as usual). Default runs are unchanged.
- scripts/dev-linux/check-cursor-walk-test.sh: a stand-in decoy channel and a new case: with CHECK_WALK_LOSE_FIRST=1 the long channel opens on try 2 and the output has the decoy line, "this try opened another channel" and "try 2".

Checks run:
- Offline: `sh scripts/dev-linux/check-cursor-walk-test.sh` 5 of 5 ok; check-cursor-walk-late-test and check-walk-step-test pass.
- Live (2026-12-15, load about 12-17, Discord signed in): `CHECK_WALK_LOSE_FIRST=1 VIMCORD_CHECK_AREAS=cursor_walk scripts/dev-linux.sh vimcord-check`: the first try typed the decoy, "this try opened another channel", back with Ctrl+K Return, "try 2" opened the long channel, no "the long channel did not open", held k 2006 ms: 88 messages in 47 moves; held j 84; "vimcord-check passed". Screenshots looked at and deleted. It waited about 8 minutes first for another slot's vimcord-check lock.

Tried and failed: nothing.

Review fix: with CHECK_WALK_LOSE_FIRST=1, finding no decoy now fails the check (before, it ran a normal first try and could pass without the retry). The decoy uses one of the 3 tries. The live run above was before this change; the path it ran did not change.

## Not verified
- The "this try opened nothing" branch (title unchanged, Escape) live: the decoy always opens another channel; covered only by the offline test's cases.
- shellcheck: not installed on this machine.
