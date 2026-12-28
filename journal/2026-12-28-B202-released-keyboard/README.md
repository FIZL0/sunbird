# B202: a key sent after Discord releases its keyboard no longer crashes Discord

## Result

Fixed on Linux. Files:

- crates/runtime-desktop/src/shortcuts.rs
- crates/runtime-desktop/src/shortcuts/linux/tests/released_keyboard.rs (new)
- scripts/microcord/keyboards.sh (new, the area mc_new_keyboard)
- scripts/microcord/vimcord-steps.sh (its source line)
- scripts/dev-linux/check-microcord.sh (help text, passes GLIBC_TUNABLES to the guest)
- scripts/microcord/README.md

## Before the fix

main's shortcuts.rs, on Linux, Microcord guest. mc_new_keyboard FAILS on main, with
`GLIBC_TUNABLES=glibc.malloc.perturb=165`. glibc overwrites freed memory with that setting, so any use of it fails.

- One pointer loop: of 3 usable runs, two crashed, around key 300 and at key 741. One passed 1000 keys.
- Four pointer loops (the final check): both usable runs crashed, at key 91 and at key 149. SIGSEGV on thread main.

All 4 crashes have dispatch_sent in the stack. The first one's stack was compared with B198's and has the same offsets.

## Cause

The core dump of B198's crash (13:08, 2026-12-28), read with gdb, shows it. The KEYBOARD_PROXY static pointed at memory already freed and used again. Its first word was not wl_keyboard's interface, and its user data was garbage (0xb329...). That address is what faulted. So the stale proxy is proved, not guessed. The copy of the core was deleted.

Discord (GPUI) makes a new wl_keyboard and releases the old one each time a pointer or keyboard comes or goes: each wtype run, each virtual pointer. That is the "NoKeymap" log line. KEYBOARD_PROXY kept the released one until the new one's first event. A sent key dispatched in between went to freed memory.

## Fix

Hook wl_proxy_destroy in libwayland-client. When it destroys the kept wl_keyboard, forget it. Sent keys and waiting real keys then stay queued until the next wl_keyboard's first event, which wakes GPUI again, so no key is lost in that gap. A key sent between two keyboards is queued too, not refused.

## After the fix

Same mc_new_keyboard, same setting: PASS, 1000 keys.

- 3 of 3 runs with four pointer loops.
- 3 of 3 runs with one pointer loop, plus one run of 300 keys.

Discord's log says "hooked wl_proxy_destroy".

Host tests: phoenix-runtime-desktop's 26 shortcuts tests pass, 2 of them new. a_sent_key_waits_for_the_keyboard_after_a_released_one FAILS when the forgetting is taken out (4 events went to the released one).

The task's check, `MICROCORD_LAG_MS=50 taskset -c 0,1 check-microcord.sh mc_click_open` with 6 busy loops on the same two cores, 9 runs: no crash in any. mc_click_open itself PASSED in the 6 runs that reached it. In one of those 6, #general did not open by its link before it, so that run as a whole failed. The other 3 stopped before any key with "vimcord is not on" (see Also seen). Run 1 was started before the review fix below, the others after it.

## After the review

- Sent keys no longer wait without limit: when the next wl_keyboard comes more than 10 s after the release, they are dropped, so an old key does nothing much later.
- The host tests now tell the new wl_keyboard from the released one, and cover real keys that wait and the 10 s limit: 28 shortcuts tests pass, 4 of them new.
- mc_new_keyboard fails when fewer than 100 new keyboards or 10 sent keys were logged, as the crash was then not tried. On the final code: PASS 3 of 3, 1000 keys each, 604 to 664 new keyboards, 94 to 106 sent keys logged.
- "Seat capabilities without a keyboard" is not handled apart: a wl_keyboard GPUI has not released is still valid memory.

## Why B2's check missed it

B2 was another crash in the same function: sent keys handed over outside wayland-backend's dispatch, a panic, not a SIGSEGV. Its vimcord-check presses one key at a time and waits. Likely, not measured: so a key was hardly ever sent in the short time between release and the new keyboard. Also likely, not measured: freed memory often still holds its old contents, so even then it may not crash. Nothing in it looked at the kept wl_keyboard's life.

## Tried and failed

One pointer loop hit the crash only about once in 1000 keys, so four are used.

## Not verified

- A real keyboard or mouse plugged in or out on a person's desktop. The same Wayland events are involved, but this was not tried with hardware.
- GPUI was only seen releasing a keyboard when it makes a new one. Its source was not read.

## Also seen

"vimcord is not on": Discord's debug shell did not answer in 60 s, before any key, and its main thread went on only when it was told to quit. 2 of 6 runs on main's code, and 3 of 9 mc_click_open runs with the fix. So it is not from this fix. Filed as B204.
