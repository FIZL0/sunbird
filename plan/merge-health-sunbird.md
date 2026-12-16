# Merge health on sunbird (R58, 2026-12-15)

Question: the run's report said 99 repairs and 15 evictions from the merge queue in a day. What is the common cause?

## Answer

One cause, not a mix: **an uncommitted edit to `plan/TODO.md` in the main checkout, which every merge also changes** (each merge ticks or removes its own task's line). The merge gate refuses to merge over uncommitted edits to a file the merge changes, so the merge stops before any test runs. The "repair" that follows has nothing to repair.

## Evidence (`.runner/run.log`, `.runner/fixer.log`)

- 24 "did not land ... out of the queue for a repair" lines (the evictions) and 24 repair sessions in `fixer.log` (2026-12-14 to 12-15). The report's 99 and 15 are a one-day window of the same counters; the log's totals are different (it also holds 12-06 to 12-08), so the exact figures were not matched.
- 23 of the 24 evictions name the same reason: "uncommitted edits in the main checkout to files the merge changes".
- Of the 24 repair sessions, 22 end "I committed nothing ... the gate stopped because the main checkout has an uncommitted edit to `plan/TODO.md`". The sampled ones name the edit: a new T102 line under "Next" (T91, 12-15 11:46), R57 marked blocked on a DECIDE (T101, 12-15 14:16), a one-line edit (T57, T60, T68 on 12-14). In several, the edit was already gone when the repair looked.
- The one real exception: B116 (12-15 03:36), a flaky test `wayland_held_key_repeats_at_compositor_rate_until_release` in `crates/runtime-desktop/src/shortcuts.rs`, which neither side of the merge touched. Repaired in 80 seconds by re-running.
- The same reason fills 223 "still not merging" lines (284 `STOPPED` lines in all): each stuck task is re-announced every half hour, 163 of them with "no repair: the repair session committed nothing". Earlier stalls (F11 on 12-06, T12 and R6 on 12-07/08, up to 6 lines an hour for 7 hours) have the same text, so this is not new.
- Waiting hurts: on 12-15 from 06:00 to 18:00 there were 16 to 20 such lines an hour, so about 8 tasks were held at once.

## Why the edit is there

The edits are plan commands run in the main checkout (`plan add`, `plan note`, `plan block`, a control session filing a task, the R57 block). They write `plan/TODO.md` and leave it uncommitted until a later commit picks it up. Any merge that lands in that window collides with it. The more tasks finish, and the more a control session files, the likelier the overlap, which is why 12-15 was worst.

## What does not fix it

- Repair sessions: they are told not to touch the main checkout, so they correctly commit nothing and report. Each costs a full session for no change.
- Sunbird code or tests: nothing here changes with them.

## Fix (all in agent-runner, which sunbird does not own)

1. Commit each plan edit made in the main checkout right away (or make it in the plan clone and push), so the checkout is never dirty when a merge starts.
2. When the gate stops only because of uncommitted edits to a plan file, do not send the task to a repair session. Wait and retry the gate (a few minutes), or commit the runner's own plan edit itself. No eviction, no repair.
3. Count such a stop as "waiting", not as a repair or eviction, so the merge health report shows real clashes.
4. Separate and minor: B116's flaky Wayland key-repeat test, in sunbird.

## Queued

Items 1 to 3 belong to agent-runner's plan; nothing was filed there (another project's plan is not changed unasked). Item 4 is filed in sunbird as a task (see `plan`).
