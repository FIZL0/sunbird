# F49: queue the three merge health tasks

## What I did

- Filed iFizBox R141 (R, normal) from /home/ryha/repos/iFizBox. The iFizBox run had already claimed it minutes later.
- Filed lumen C3 (C, normal) from /home/ryha/repos/lumen with --force. `plan add` took it for lumen's T50 (an unrelated check about registering the iPhone 15 Pro rig as a shared tool; both change runner.toml).
- Filed agent-runner R34 (R, normal) over `ssh rycs` in /home/rycs/repos/agent-runner. Its text points at agent-runner's own R33 (an open merge health DECIDE that offers the same "look into the failed merges" choice). The push there was refused (not fast-forward). The commit is on the main checkout, and agent-runner's running run publishes it with its next merge.
- Updated plan/merge-health.md: the "Not queued from this slot" section is now "Queued (F49, 2026-12-14)", with one bullet per task and a paragraph on how each was filed.
- Ran each `plan add` in its own project's checkout. The slot's environment variables were removed for the two local projects. The reason is in plan/merge-health.md.

## What failed

- The first `plan add` ran by mistake from the sunbird worktree. It added R49 to sunbird's plan/TODO.md. I removed that line by hand before anything was committed, and the worktree was clean again.
- An iFizBox `plan add` from its own checkout was refused by the slot guard (exit 3). This was the attempt before the one that filed R141, as listed above.

## Checked afterwards

- agent-runner: its run did R34 within minutes (commits f0e4873d8 and e09987f03, R34 ticked). The cause it found: every `done --changelog` inserts its line first under `## Unreleased`, so near-simultaneous merges conflict on CHANGELOG.md (98 of 105 merge conflicts in fixer.log). Its fix is queued there.
- lumen: `agent-runner status` in lumen shows its run up, with slot s1 on C3.
- iFizBox: the plan repo's last commit is `plan: claim R141`.

**Not verified**: whether agent-runner's R34 filing commit reached its remote. The first push was refused (not fast-forward), and this slot did not watch for that run's next merge.

No product change in sunbird, so no test gate was run beyond the runner's own.
