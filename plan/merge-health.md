# Merge health, 2026-12-14

The person answered "Do all three". Each change belongs to another project's plan, so none is a sunbird change.

| Project (machine) | What was off | Change to queue |
|---|---|---|
| iFizBox (omarchy-desktop) | 5 repairs and 3 evictions from the merge queue in a day | R: find the common cause of the failed merges in `.runner/run.log` |
| lumen (omarchy-desktop) | merges slow: median 0 min, worst 55 h 48 min from finished to landed, one gate at a time | C: set `[run] gates_max = 3` in `runner.toml` |
| agent-runner (omarchy-corsairai, ssh `rycs`, `/home/rycs/repos/agent-runner`) | 53 repairs and 49 evictions from the merge queue in a day | R: find the common cause of the failed merges in `.runner/run.log` |

## Not queued from this slot

`agent-runner plan add` refuses from a slot of another project ("this slot works on sunbird"), and
the runner's guard is deliberate, so it was not worked around. The three tasks are filed from a
control session in each project (iFizBox and lumen on this machine, agent-runner via `ssh rycs`):

- iFizBox: `plan add R "Merge health on iFizBox: 5 repairs and 3 evictions from the merge queue in a day (2026-12-14). Find the common cause in .runner/run.log and queue the fix. Check: the journal names the cause with run.log lines." --files plan/merge-health.md --pri normal`
- lumen: `plan add C "Merge health on lumen: set [run] gates_max = 3 in runner.toml (merges took median 0 min, worst 55 h 48 min, one gate at a time). Check: runner.toml has gates_max = 3 and the run starts." --files runner.toml --pri normal`
- agent-runner: `plan add R "Merge health on agent-runner: 53 repairs and 49 evictions from the merge queue in a day (2026-12-14). Find the common cause in .runner/run.log and queue the fix. Check: the journal names the cause with run.log lines." --files plan/merge-health.md --pri normal`

The saved option file listed `agent_runner/merge_queue.py` as `--files` for both research tasks. A
research task changes no code, so the commands above name a findings file.
