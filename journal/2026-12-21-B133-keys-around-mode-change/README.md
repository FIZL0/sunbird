# B133: keys typed around a mode change are lost or misplaced

Task: vimcord lost or misplaced letters typed right around a mode change (audit A4). Also A7: the single HELD slot in
crates/runtime-desktop/src/shortcuts.rs. The task line said "still broken after B101".
Files: crates/runtime-desktop/src/key_order.rs (new), shortcuts.rs, the wasm_shortcut_pressed path in crates/runtime,
plugins/vimcord/src/message_keys.rs and lib.rs, wit/ui.wit, and the new tests.

## Why B101's check missed it

B101's check held k in a long channel (VIMCORD_CHECK_AREAS=cursor_walk, the "k held" lines). It never changed mode and
never typed a second key while the plugin handled the first, so it could not see this. B101 was about the held key's
speed and cursor bar. That was another fault.

## Cause

The hook decides on Discord's thread at once whether a plugin holds a key. The plugin changes the keys it holds only
later, on other threads. A key typed in between was judged before the plugin had claimed it.

## Before (main's code)

Main's logic, with only tests and a test-only stand-in plugin added (commit 61988265). The new tests were run and
failed on main's behaviour:

    cargo test -p phoenix-runtime-desktop shortcuts: 10 passed, 2 failed

The two:

- a_letter_right_after_i_is_typed: left [(23, 0)], right [(35, 1), (35, 0)]. The h (35) never reached Discord, and
  i's (23) stray release did. That is A7.
- a_command_right_after_escape_types_nothing: failed too, "j is the plugin's in NORMAL". Its left side was an empty
  list, because the assert ran before the stand-in plugin had handled Escape. Two events had already reached Discord,
  which ended the wait. The printed values do not themselves show the j, so the failure message is not the proof; the
  order of the events is.

## The fix

- key_order.rs is new. While a taken press is being handled, or keys the plugin sent have not reached Discord yet,
  later real keys wait in order. Each is then decided by the shortcuts held at that time. Sent keys go first.
  It covers Wayland and X11.
- A release waits only behind its own press, so letting go of a taken key ends its repeat at once.
- The wait is limited to 2 s, longer than focus-list's 1.5 s. After that the waiting keys go on as before the fix.
  Focus leaving also lets them go.
- Taken keys held down are now a set, not one slot. X11 clears the set on FocusOut (A7).
- crates/runtime: wasm_shortcut_pressed keeps a guard until the plugin's handler has returned, or will never run.
- vimcord: x, p, f and U (delete, pin, forward, mark unread), and the fallback reaction list, wait on a dialog or a
  request. They now run in a deferred call, on the message the cursor was on at the press. Otherwise the next keys
  would wait up to 2 s for them. r, e and + stay inside the press, so text typed right after them waits for INSERT.
  The change is in message_keys.rs and lib.rs. press.rs needed no change.
- wit/ui.wit documents the waiting for plugin authors.

## After

- The same two tests pass.
- 17 shortcuts tests pass.
- New tests also cover a burst through both modes with Shift, a hung plugin, focus leaving, releases on rollover (A7),
  and X11.

## What failed on the way

The new tests first failed now and then: 5 of 24 runs. A press left in the worker by one test reached the next test's
stand-in plugin. hooks() now waits for the worker and resets the shared state. After that, 48 of 48 runs passed,
eight at a time.

Also run:

- phoenix-runtime-desktop type-checks for x86_64-pc-windows-gnu.
- vimcord builds for wasm in release.
- vimcord-host-tests: 187 passed. phoenix-runtime: 61 passed.

The done gate is the runner's.

I used sed -i once, on the new test file, against the brief's rule. The result was checked.

## Live runs

scripts/dev-linux.sh vimcord-check, once with main's code and once with this branch, machine nearly idle.
check-insert-keys.sh has a new step that types ihello Escape jk ix Escape in one go, three times.

- Areas box and insert_keys: every older step passed on both. The new step failed on both because of its own mistake
  (wtype refuses -d 0), since corrected.
- Area insert_keys again: main and the branch both passed, and the box read hellox in all three rounds on both.

## Spec review

It found two faults in the order of keys, both fixed:

- The flag for sent keys was read before the count of running presses, so a waiting key could pass a key the plugin
  had just sent. It is read after now. No test shows that window.
- A key that had waited started its repeat while another key still waited, and the repeats ran ahead. New test
  a_waiting_key_is_not_overtaken_by_the_repeat_of_the_one_before fails without the guard and passes with it.
  18 shortcuts tests then passed in 48 of 48 runs.

Left as they are, on purpose:

- The 2 s limit can pass when vimcord tries focus-list several times, or on a slow network after r. Keys then go by
  the old shortcuts, as before the fix. A longer limit would freeze the keyboard longer when a plugin hangs.
- A7 also suggests passing on a repeat no plugin holds any more. A held i would then type iiii once INSERT starts,
  so such repeats are still dropped.

## Not verified

1. The fault itself was never seen in live Discord. The new live step passes on main too (see Live runs), so it guards
   against a regression and does not prove the fix. Filed as B133a, a part of B133: the same step under load.
2. The deferred x, p, f and U were built but not tried (B133a).
3. X11 only through the fake xcb.
4. Nightly rustfmt is not installed here, so formatting was matched by hand.
5. macOS and Android were not built.
