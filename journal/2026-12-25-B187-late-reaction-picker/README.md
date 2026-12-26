# B187: a slow Discord no longer opens the reaction picker after vimcord said it did not open

Fixed 2026-12-25 on task/B187.

Why B101's check missed it: B101 was about a held k in a long channel. Its check (cursor_walk) only holds j and k and never presses +, so it never runs ui.open-reaction-picker. B187 is a different fault, found by B184's mc_react check, not B101 come back.

Cause: in crates/runtime-desktop/src/reactions/picker.rs the call waited 1 s for the outcome. on_jump (Discord's thread) checked that the call was still wanted only before act_now, so a call giving up while act_now ran reported failed and the picker opened anyway.

## Before (the check failing on main)

- Host test `a_call_fails_only_when_its_act_never_runs`, on main's logic (only the functions answer and run extracted, no behaviour change; the first wip commit): FAILED, "the act ran past the wait and opened the picker".
- Live: main's logic with a temporary 1.3 s sleep at the start of act_now, to stand in for the hang. `scripts/dev-linux/check-microcord.sh mc_react` (Microcord, disposable account): FAIL. Each time the log shows "Discord did not take the call in 1s", "cannot open the reaction picker: failed", and the toast "Discord's reaction picker did not open on that message". Then "opened on message" and a foreground hang of 1329 to 1611 ms. Same as the report. Typed letters then ran as keys and Return added no reaction.

## The fix

- A call is noted as taken under the same lock the wait uses, so it is either taken or gives up, never both.
- A call not taken within 1 s fails as before, and its late F6 opens nothing.
- A taken call waits on for its outcome, up to 10 s more, so a Discord stuck for good does not hold the plugins' thread for ever.
- Chose waiting on over telling the caller late: no new API, and vimcord needs no change.
- ui.reply-to and ui.edit-message share the code and get the same fix.

## After

- The host test passes, both halves: taken and slow is ok; never taken is failed, and its act never runs.
- `mc_react` with the same temporary sleep, 2 runs: every + press (3 per run) opened the picker and went to INSERT, with no failure toast, and hangs of 1321 to 1350 ms. Run 1 FAILED on another step: after a click outside the picker the bar still said INSERT 1 s later, though the picker was closed. vimcord's "closed without a key: NORMAL" line came only as Discord quit. Cause not found; filed as T151. Run 2 PASS.
- `mc_react` without the sleep (the real fix), 1 run: PASS. Load was about 14 to 22 on 16 cores. The sleep is removed.

## Filed

- B188: media_viewer.rs has the same race, read from the code, not seen live.
- T151: the outside click that came back late (see After).

## Not verified

- A natural hang (only the added sleep was tested).
- The 10 s limit running out (no test).
- A slow ui.reply-to or ui.edit-message live (same code path).
- Why the outside click came back late once (T151).
- rustfmt was not run: nightly rustfmt is not installed here, style matched by hand.

## Spec review

The test's check that a call which gave up runs nothing could not fail (`run` catches the panic it used).
Fixed: it now looks for a message from the act, and fails with the give-up check in `run` turned off.
The 10 s limit's comment now says that the act may still end after it. B188 and T151 are plan entries only.
