# B204: vimcord's check gave up on a Discord that was still starting

## Result

Fixed. Files:

- scripts/dev-linux/vimcord.sh (enable_plugin, and the vimcord help)
- scripts/dev-linux/vimcord-check.sh (help only)
- scripts/dev-linux/check-microcord.sh (passes VIMCORD_SHELL_WAIT to the guest)

scripts/dev-linux.sh needed no change.

## Before the fix

main's code, with `MICROCORD_LAG_MS=50 taskset -c 0,1 scripts/dev-linux/check-microcord.sh mc_click_open` and 6 busy loops on cores 0 and 1. 3 runs:

- Run 1 passed. Discord's main init was at 59723 ms.
- Run 2 FAILED: "The debug shell did not answer in 60 s", then "FAIL: vimcord is not on". Discord's log says main init was at 61882 ms after process start.
- Run 3 turned vimcord on (main init at 55263 ms), but mc_click_open failed on click 1, with no cursor bar. gdb was pausing Discord in these runs, which may be why. Not looked into. Not seen in the 10 runs after.

Kept logs of earlier runs (~/.cache/sunbird/microcord-check.*): all 5 that stopped before any key had main init at 60181 to 90116 ms. All runs that got vimcord on had it under 60000 ms.

## Cause

Not a hang. Not a frame the headless sway does not draw.

A gdb stack 28 s after start shows Discord's main thread in phoenix::init -> phoenix_runtime_desktop::prepare -> server_list::install -> located::get -> phoenix_sigs::index. So Sunbird's loader is reading Discord's code before Discord's own main. A second stack at 62 s in a slow start (30 busy loops, main init at 73971 ms), so past the old limit, shows the same: phoenix::init -> prepare -> discord::install -> located::get -> phoenix_sigs::locate::http. It is CPU work: the process used 11 s of user time at 20 s, 18 s at 40 s, and 22 s at 55 s.

The check's guest gets a new data folder each time, so each start is a first start with no saved results (located.rs saves them). Main init comes about 10 s after the start on an idle machine, and at 53 to 68 s on two cores with 6 busy loops. The two kept logs at 87 and 90 s are from other runs, whose load is not known. The debug shell only starts after that, and enable_plugin gave up at a fixed 60 s.

Why B202 read it as a hang that ends when told to quit: a check that fails there does not know Discord's pid yet, so it does not tell Discord to quit. The cleanup waits 30 s and then ends sway. By then Discord had loaded fully and sat idle in epoll (seen at 75 s in run 1's process: state S, ep_poll), so its log was silent until sway's end broke its connection ("Broken pipe"). That is the log that "runs on at once".

## Fix

enable_plugin waits up to VIMCORD_SHELL_WAIT seconds (default 300). It gives up early, with its own message, once a discord-phoenix process was seen and then gone at three looks in a row. The crash screen Discord leaves after a panic (--ui-crashed) does not count as running. A Discord that dies before the first look is not noticed and costs the full 300 s.

## After the fix

Same check, 6 busy loops, 10 runs in a row: vimcord turned on and mc_click_open PASSED in 10 of 10. Main init was at 52672 to 61910 ms. Only run 3 (61910 ms) was past the old 60 s limit.

Same check, 12 busy loops, 2 runs, to be clearly past the old limit: vimcord turned on in both, with main init at 106460 and 104754 ms. Both runs FAILED later, on other steps: #general did not open by its link in either (B202 saw that once at 6 loops), and in one, click 2 of mc_click_open left no cursor bar. That load is over what the task asks; the #general step is filed as T162.

A stand-in clock, api and pgrep around enable_plugin (a temporary script, not kept):

- Shell answers at 90 s: old code fails at 60 s; new code turns vimcord on.
- Discord gone at 30 s: new code stops at 32 s.
- Never answers: new code stops at 300 s.

The runs above were before the review. It found that check-microcord.sh did not pass VIMCORD_SHELL_WAIT on, and that a crash screen counted as a running Discord. Both fixed. discord_starting was tried on real processes named discord-phoenix: only a crash screen is "not up", one beside a normal Discord is "up".

The final code, 11 runs (some with a temporary trace line in the wait, removed after): vimcord turned on in 10.

- 6 loops, 3 runs: on in 3, main init 55577 to 59194 ms. In one, #general did not open by its link (T162). Three more were planned; the session was cut off.
- 12 loops, 5 runs: on in 4. One at main init 110384 ms, where #general did not open by its link; three at about 30000 ms, on a machine with little else to do, passed whole.
- 30 loops, 3 runs: on in 3 and passed whole, main init 73971, 58213 and 80163 ms.
- The run where vimcord did not turn on (12 loops): Discord was gone about 61 s after its start, still in the loader, and the check said so at once. This is not the bug here: the old one had a live Discord. Why it exited is not known: no core dump, no out-of-memory kill in the journal, no panic in its log. It did not come back in the 10 runs after.

## Tried and failed

gdb from the host without `set sysroot /` found no symbols, because Discord is in another mount namespace.

## Not verified

- Why Discord exited in that one run (above). Its exit status was not caught; the trace for it was added after, and never fired.
- A real panic that opens the crash screen during the wait was not made.
- `scripts/dev-linux.sh vimcord` and vimcord-check on a person's own account were not run. They use the same function.
- shellcheck is not installed here, so it was not run.

## Also seen

The cleanup's message "Discord still runs 30 s after it was told to quit" is printed even when the check never knew Discord's pid, so it never told Discord to quit. Left as it is.
