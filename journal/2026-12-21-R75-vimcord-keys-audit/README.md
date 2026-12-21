# R75: audit of vimcord's keys

Result: 12 findings, 2 of them high. A key held a moment too long runs its act again on every key repeat (a long
`Space p` pins the message under the cursor), and the letters typed right after `r` run as NORMAL keys until the
host has answered. No prefix can strand. The full report is kept off the repo:
`/home/ryha/.local/share/vimcord-audit/plugin.md` (K1 to K12, each with file and line, what was tried to disprove
it, and the fix).

## What I did

- Read `plugins/vimcord/src` (lib, press, keymap, message_keys, message, open, cursor, help, hints, which_key,
  status), the host-tests crate, README.md and FEEL.md, and the host only where a key's effect depends on it:
  how a press and a key repeat reach a plugin (`shortcuts.rs`, `session.rs`, `imports.rs`) and what a dialog does
  with keys (`modal.rs`).
- Traced each mode and each pending key through `press::press` and `keymap::step_at`, then each message key
  through `message_keys::run` for what it does between the key and the host's answer.
- Wrote 11 host tests that state the right behaviour: `r75_host_tests.rs` in this folder. All 11 fail on main at
  f60375ac; the keymap's own 82 tests pass beside them. They prove K3 and K4, the plugin's half of K1 and K2,
  and five of K10's doc lines (three `feel_*`, `g_x_opens_something`, and K4's README test). K1's tests feed a
  second press of the key, as the plugin gets it: it cannot tell a repeat from a tap, which is the bug, so the
  fix has to mark repeats before these tests are moved over (B135 says so). K2's test shows only that `r` leaves
  NORMAL on; the wait itself is in `message_keys.rs`, traced. The other findings are traced in code only: `press.rs`, `cursor.rs` and `message_keys.rs` call the host and have
  no host test (that is K12).
- Compared README.md, FEEL.md, `help.rs`, `hints.rs` and the code comments with `keymap.rs`: 14 differences (K10).
- Looked for unused code with a name count over the source files: none; what is there is test-only entry points.
- Filed each finding as its own task, all after R75: B135 and B136 high; B137, B138, B139, F54, B140, B141, B142,
  D4 (after D3), B143 and C8 Parked.

## To run the proof tests

They are in no crate, so the gate does not run them. Add to `plugins/vimcord/host-tests/src/lib.rs`, without
committing it:

    #[cfg(test)]
    #[path = "../../../../journal/2026-12-21-R75-vimcord-keys-audit/r75_host_tests.rs"]
    mod r75;

then `cargo test -p vimcord-host-tests r75`. Expect 11 failed. I ran them from a scratch crate outside the repo
that includes `keymap.rs`, `message.rs` and this file by path, so the worktree's code stayed untouched.

## Decisions

- The high queue is for "a wrong send" by the task's rule. I put K1 there because a pin posts a notice to the
  whole channel, and K2 because the reply's text can end up sent in another channel. K3 (Return may join a ringed
  voice channel) stays Parked: what Enter does there was never tried, by the README's own words.
- No findings page and nothing under Needs you: the task names the report's place, and the Parked list is where
  the person picks.
- "As in R74" says no subagents. The audit, the report and the tasks' texts are my own work, with no docs
  subagent. The one exception is the spec review `done` asks for, which sees only this folder's diff.
- ux.md already has the product side of three things (`p` asks, Return's two meanings, Escape after `r`). I filed
  only `p` (F54), which the task lists by name, and named the others in the report.

## Tried and failed

- Nothing failed. A first draft of the Return test asserted on Discord's focus, which the keymap does not model;
  it now asserts that nothing gave the focus back before a ring key is sent.

## Not verified

- Nothing was run in Discord, by the task's rule (no live vimcord-check). So every effect on Discord's side is
  from the README or from how Discord usually behaves: what Enter does on a ringed voice channel, whether a click
  on an emoji closes the picker, what the numpad's Enter does.
- How long the web request behind the first `r` takes: traced, not timed.
- The repeat on X11: read in `shortcuts.rs`, not traced as far as Wayland's.
- Which of "this server" (hints.rs) and "this channel" (README) is true of `Space s s`.
- `look.rs`, `look_shown.rs`, `dm_list_walk.rs`, `dm_list_scroll.rs`, `channel_open.rs`, `hold_speed.rs` and
  `cursor_steps.rs` were read only where a key goes through them.
