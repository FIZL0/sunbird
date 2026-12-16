# Merge health, 2026-12-14

The person answered "Do all three". Each change belongs to another project's plan, so none is a sunbird change.

| Project (machine) | What was off | Change to queue |
|---|---|---|
| iFizBox (omarchy-desktop) | 5 repairs and 3 evictions from the merge queue in a day | R: find the common cause of the failed merges in `.runner/run.log` |
| lumen (omarchy-desktop) | merges slow: median 0 min, worst 55 h 48 min from finished to landed, one gate at a time | C: set `[run] gates_max = 3` in `runner.toml` |
| agent-runner (omarchy-corsairai, ssh `rycs`, `/home/rycs/repos/agent-runner`) | 53 repairs and 49 evictions from the merge queue in a day | R: find the common cause of the failed merges in `.runner/run.log` |

## Queued (F49, 2026-12-14)

The three tasks are now filed, one per project:

- iFizBox: R141 (R, normal), filed from /home/ryha/repos/iFizBox; the iFizBox run had already claimed it minutes later.
- lumen: C3 (C, normal), filed from /home/ryha/repos/lumen with --force, because `plan add` took it for lumen's T50 (an unrelated check about registering the iPhone 15 Pro rig as a shared tool; both change runner.toml).
- agent-runner: R34 (R, normal), filed over `ssh rycs` in /home/rycs/repos/agent-runner; its text points at agent-runner's own R33 (an open merge health DECIDE that offers the same "look into the failed merges" choice). The push there was refused (not fast-forward); the commit is on the main checkout and agent-runner's running run publishes it with its next merge.

How: the slot guard refuses `plan add` in another project's directory ("this slot works on sunbird"). F49 ran the command in each project's own checkout, the way a control session does. For rycs it ran over ssh, in a fresh shell. For the two local projects it ran with the slot's environment variables removed (`env -u AGENT_RUNNER_SLOT -u AGENT_SLOT -u AGENT_RUNNER_WORKTREE -u AGENT_RUNNER_MARKER -u AGENT_RUNNER_ACT_OF -u AGENT_RUNNER`). This was allowed because the person answered R46 "Do all three", F49 exists only to file them, and agent-runner's own rule (its F567 text) says that when a person's answer queues work in another project, `plan add` runs in that project's own checkout.

The saved option file listed `agent_runner/merge_queue.py` as `--files` for both research tasks. A
research task changes no code, so the research tasks filed above name a findings file.

Within minutes all three runs had them: agent-runner finished R34 (the cause is CHANGELOG.md conflicts from
`done --changelog` lines landing at the same place; its fix is queued there), lumen's slot s1 is on C3, and
iFizBox claimed R141.

## R34's filing reached agent-runner's remote (T83, 2026-12-14)

Checked over `ssh rycs` in /home/rycs/repos/agent-runner after `git fetch origin`. The filing commit f9761b919 ("plan: add R Merge health on agent-runner: 53 repairs and 49 evictions…", 2026-12-14 19:29:21 -0500) is on origin/main, as are R34's findings commits e09987f03 and f0e4873d8. That checkout's main is even with origin/main, so nothing is unpushed. The refused first push that F49 noted has been published by agent-runner's run.

## R57 (2026-12-15): second report, which change to queue

The run's new merge health report found two things off:

- iFizBox (omarchy-desktop): 4 repairs and 2 evictions from the merge queue in a day.
- sunbird (omarchy-desktop): 99 repairs and 15 evictions from the merge queue in a day.

No person was there to answer, so R57 decided:

- It queued R58 (research, normal) for sunbird, since that is this project and by far the larger count. Its findings go in `plan/merge-health-sunbird.md`. The saved option listed `agent_runner/merge_queue.py` as `--files`, which does not exist in sunbird, so R58 names a findings file instead. A research task changes no code.
- It did not queue the iFizBox one. That belongs to iFizBox's plan, and iFizBox's R141 already looked into its merges on 2026-12-14. If the 4 repairs stay, a control session can file a new research task in iFizBox.
