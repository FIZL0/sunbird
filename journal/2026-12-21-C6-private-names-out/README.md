# C6: private names out of the repo

Task: remove private names from this public repo. The audit (R74) listed names of people, a display name, servers, channels and two message ids in journals, plan/DONE.md and a test script.

What changed:
- Journals and plan/DONE.md: each listed name is now a kind, such as "a DM", "a server", "a message id" or "channel A/B/C".
- The made-up channel name in the cursor-walk test is now a plain placeholder. The same name in a comment in scripts/dev-linux/check-cursor-walk.sh is fixed too. The audit did not list it.
- journal/2026-12-10-R19a1-roving-state-clean-start/README.md: bare channel names beyond the audit's two lines are replaced.
- The audit's plan/TODO.md line (B128) had moved to plan/DONE.md, and it is fixed there. No open plan text needed a change, since the line was already done.
- The do-not-type channel name stays. It is the honeypot pattern the scripts match on.
- Git history is untouched. Rewriting it is a decision for a person, and the audit already filed it.

Checks:
- `sh scripts/dev-linux/check-cursor-walk-test.sh` passed, all 11 cases.
- `git grep` for the old words in journal, plan and scripts finds nothing.
- `agent-runner plan edit`, named in the task, does not exist in this runner version.

Not verified: names cannot be found by a pattern. Only the places the audit listed, plus the same words elsewhere, were fixed. Names the audit missed, or that were added after its cut-off commit, were not searched for.
