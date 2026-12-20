# T112: the failed merge gate was not a vimcord or sunbird fault

agent-runner's merge gate time limit counts the time a run is paused, so B125's gate failed after an almost 9 hour pause. Nothing in sunbird was changed; the fix belongs in agent-runner and waits for the person's OK to file it there.

## Task

Make "plugins release build (vimcord), gate timed out while the run was paused" robust. It is a build step of B125's merge gate, not a test. The name came from the repair session (.runner/fixer.log).

## Timeline

From .runner/run.log: B125's merge gate started 2026-12-19 23:55:06. Everything was paused at 23:55:16. The pause was taken back 2026-12-20 08:50:43, and in that same second the gate was marked failed.

.runner/merge-gate.log shows all tests passing, then "Compiling vimcord", then "(gate timed out)".

## Cause

agent-runner 0.130.0, agent_runner/gate_pool.py: GatePool._shell waits with p.communicate(timeout=self.timeout). The cap is gate_cap(), 90 minutes by default. A pause stops the gate's process group (SIGSTOP), but the clock keeps running, so any pause longer than what is left of the 90 minutes fails the gate.

merge.py's older path waits with quiet.communicate, which leaves paused time out (pause_hold.held_total). The gate pool does not. The main branch, read over ssh, has the same _shell code.

Only the wall clock races against the pause. No shared port, file or other process is involved.

## Reproduction

A throwaway script drove the installed GatePool (1 s gate, 4 s cap). Not paused: pass. Frozen 6 s: fail, "(gate timed out)". Same freeze with pause_hold.communicate: pass. Same wait, gate really hangs (20 s): still fails at the cap. The script set pause_hold.SINCE and TOTAL by hand; it did not pause a real run.

## Proposed fix (not made)

In agent-runner, GatePool._shell: replace p.communicate(timeout=self.timeout) with pause_hold.communicate(p, self.timeout). Add a test in tests/test_gate_pool.py: paused past the cap passes, and a real hang still ends.

## Decisions

- No change in sunbird. Nothing here can stop the runner's clock.
- Raising [run] gate_max_minutes would only widen the timeout, which the task rules out, and a long enough pause would still break it.
- Not filed in agent-runner. This run's rules say to change only sunbird, its plan included, unless the person asks. The task ends on that question.

Until it is fixed, a pause longer than about 90 minutes during a merge gate can fail that gate again. The runner then reruns it through a repair session, as it did for B125, which landed. The plugins release build (cargo build --release --locked in plugins/) passed here, exit 0.

## Not verified

- The fix inside agent-runner itself (not made).
- A real run paused past 90 minutes, with the fix.
- The whole cargo test --workspace was not run here, as no code changed. The merge gate runs it.
