# T92: the Wayland held-key repeat test raced its own clock

## What I did

- Task: make the test `shortcuts::linux::tests::wayland_held_key_repeats_at_compositor_rate_until_release` robust. It failed under load in B116's merge gate and passed when run alone.
- The merge gate log showed the panic "then the rate". That is the per-gap check in shortcuts.rs: each two repeats must be at least 10 ms apart.

## Cause

- The repeater thread (`repeater` in crates/runtime-desktop/src/shortcuts.rs) reads the clock (`now`), then calls `input_waiting()` and `fire()`, and schedules the next repeat at `now + every`.
- The test notes each repeat's time inside `fire()`, which is after that clock read.
- When the thread is held up under load between the two, one repeat is noted late, while the next comes on schedule. The measured gap is then below 10 ms, although the repeater did keep the rate.
- So the failure is wall-clock time measured at a different point from the one the schedule uses. It is not a timeout that needs widening.

## Fix

- Test only, no product change. The per-gap check is replaced by a cumulative one: repeat n must come no sooner than pressed + 40 ms delay + (n-1) * 10 ms.
- That bound holds under any load, because load only makes repeats later. It still fails for a repeat that ignores the delay or the rate.

## Verified

- A temporary probe in the same test binary counted how often the old per-gap check would fail. The probe was removed before commit.
- A stress script ran the test binary as 48 copies at once on 16 cores, for 10 rounds: 480 passed, 0 failed with the new check. The old check would have failed 7 times, with gaps from 8.94 to 9.997 ms.
- `cargo test -p phoenix-runtime-desktop --lib shortcuts::linux` passes (10 tests). Clippy shows nothing on the change.

## Tried and failed

- Nothing.

## Other shared state checked

- HELD, REPEAT, FIRED and INPUT_WAITING are only touched by tests that hold the HOOKS lock.
- The release check is safe: `fire()` runs with REPEAT locked, so `stop_repeat` waits out a repeat that is under way.

## Not verified

- Nothing.
