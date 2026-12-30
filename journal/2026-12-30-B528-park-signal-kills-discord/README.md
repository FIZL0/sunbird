# B528: the park signal kills Discord at its start

## Result

Fixed. Before its first hook on Linux and Android, `crates/hook/src/shadowhook.rs` `init()` now sets a no-op SIGRTMAX handler (SA_RESTART | SA_ONSTACK) where the action is still the default. So what sunhook restores after a hook never kills the process. The handler is not SIG_IGN, because child processes inherit SIG_IGN. An action that somebody else set is left alone.

sunhook itself is unchanged. The fix that belongs in sunhook is upstream's, and only the person sends it.

## Cause

T167 proved it (its README and late.sh). A thread that is late in one hook round keeps SIGRTMAX queued. The next round counts that thread as parked, so sunhook restores the default action while a signal is still queued, and the process is killed (exit 192).

The task text also says the check was still broken after B191. The runner added that part, and it is wrong. The task says to ignore it. That is a different bug.

## Before the fix

On main's code, with only the new test added, `shadowhook::tests::a_late_park_signal_never_meets_the_default_action` failed: `assertion left != right failed: after init, left: 0, right: 0`. Zero is SIG_DFL.

`load.sh b528-before 12 3` (12 busy loops on cores 0 and 1, MICROCORD_LAG_MS=50, mc_click_open): link commands were killed by signal 30 (exit 192) 6, 6 and 7 times in runs 1, 2 and 3.

## After the fix

The same test passes. It checks after init, after a hook and after an unhook. All 12 phoenix-hook tests pass.

`load.sh b528-after 12 5` and `load.sh b528-after 30 5`: no "signal 30" line in any of the 10 runs.

mc_click_open still fails under load, for other reasons. None of them is a killed command:

- 12 loops: 4 of 5 runs passed.
- 30 loops: 0 of 5 runs passed. The failures were "no cursor bar on screen" and "icon did not open it". In run 2, #general did not open within 10 s because the link command was still starting.
- The unfixed runs failed at click 1 too, in 2 of 3.

That is T168, which got a note.

Clippy is clean for phoenix-hook on the host, on aarch64-linux-android (NDK 29) and on x86_64-pc-windows-gnu. rustfmt nightly is not installed here, so the code was formatted by hand.

## Not verified

- Android: compiled and linted only, not run on a phone. There is no before and after there. It is the same C code as on Linux.
- armv7-linux-androideabi and Apple or arm64 Linux targets were not compiled. The armv7 target is not installed. The Apple code path is untouched.
- The kill was not traced inside Discord itself. It is inferred from the exit code, and from the kills stopping with the fix.

## Left behind

~/.cache/sunbird/microcord-check.b528-* (disposable accounts only).
