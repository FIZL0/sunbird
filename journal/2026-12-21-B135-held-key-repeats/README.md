# B135: a held key's repeats came as presses, so a held p pinned and unpinned by turns

Task: a plugin could not tell a key repeat from a press. The Linux host sent one press per repeat while a key was
held: a held p pinned and unpinned by turns, Space p held too long opened the pins and then pinned the message under
the cursor, Space r marked the server read and then opened a reply, and Return opened a browser tab per repeat (audit
R75, K1). Result: a new plugin call, ui.add-shortcut-with-repeats(tag, repeats, shortcut). vimcord holds its keys
with it and lets only its motions repeat. The task line said "still broken after K1".
Files: wit/ui.wit, crates/runtime/src/lib.rs, crates/runtime/src/wasm/imports.rs, crates/runtime-desktop/src/shortcuts.rs,
crates/runtime-desktop/src/shortcuts/linux/tests/key_order.rs, plugins/vimcord/src/key_repeat.rs (new),
key_repeat_tests.rs (new), lib.rs, press.rs, host-tests/src/lib.rs.

Live run: not done here. It was queued behind another slot's vimcord-check, which held the one live lock, and I
stopped it before it started, as the runner asked this long session to end. Filed as B135a: cursor_walk and list_hold.

## Why K1's check missed it

The runner's "still broken after K1" is a false match. The K1 in the task text is finding K1 of audit R75. The ticked
task K1 was a concept page about scrolling, and its check (the page is published) has nothing to do with key repeats.
Nothing was fixed for this before.

## Before (main's code)

At fe45aa60, the commit before this work, r75_host_tests.rs was mounted in vimcord-host-tests unchanged, and
`cargo test --locked -p vimcord-host-tests a_repeat_` gave 0 passed, 2 failed:

- a_repeat_of_space_p_does_not_pin_the_message: left: Some(Pin), right: None
- a_repeat_of_a_sequences_last_key_does_nothing: [Space, R, R]: the repeat gives act Some(Reply { ping: true })

Host half: with the two repeat calls in shortcuts.rs handing repeats on unmarked, as main does, the tests
a_held_keys_repeats_reach_the_plugin_marked and x11_repeats_reach_the_plugin_marked both fail. Every repeat arrives
as `false`. Main has no mark at all, so the tests cannot compile on main itself.

## The fix

- New call ui.add-shortcut-with-repeats (wit/ui.wit). A repeat sends `press` to `repeats` instead of `tag`, or goes
  nowhere with `none`. add-shortcut is unchanged: its repeats still come as presses to the same tag.
- shortcuts.rs marks each repeat, and imports.rs and lib.rs carry the tag through to the plugin.
- vimcord holds all its keys with the new call. key_repeat.rs lets only j, k, J, K, u, d, Ctrl-e/y/d/u/f/b repeat
  (in a list pane j, k, Ctrl-d and Ctrl-u move the ring) and h, j, k, l while they move the reaction picker's
  selection. Whether a hold repeats is settled at its press (LastPress), so the last key of a sequence never repeats:
  g d held does not page down. Everything else runs once per press, including Ctrl-o, Ctrl-i, g g, G, Space Space
  and Backspace.
- Why a new function and not a new case of the `event` variant: a component built against the old variant would no
  longer match the host's type, so installed plugins would stop loading. A new function leaves them as they are.

## After

- The two audit tests moved into plugins/vimcord/src/key_repeat_tests.rs with the repeat marked, plus four more there.
- Two host loop tests in crates/runtime-desktop/src/shortcuts/linux/tests/key_order.rs.
- One tag test in crates/runtime/src/wasm/imports.rs.
- phoenix-runtime 62, phoenix-runtime-desktop 182, vimcord-host-tests 193 passed. All plugins build for wasm in release.

Spec review: no behaviour bug. It found that the new wit doc did not say repeats come on Linux only: fixed. It also
noted that the host tests copy the few lines of press.rs and lib.rs that route a repeat, so a mistake in that wiring
would show only in the live run (B135a).

## Not verified

0. That held j and k still repeat in live Discord (B135's third check): see Live run above, filed as B135a. The host
   tests show every motion repeating in every pane, but the wiring in press.rs and lib.rs was only built, not run.
1. A held p, Space p or Return in live Discord. One press already pins in a real channel or opens a browser, so the
   host tests cover both halves instead.
2. X11 only through the hook's own filter function, not a live X11 session.
3. macOS and Windows not built: their code calls the unchanged `take`.
4. Nightly rustfmt is not installed, so the format was matched by hand.
5. JS plugins (phoenix.ui.addShortcut) still get each repeat as a press. That is unchanged and not part of the task.
