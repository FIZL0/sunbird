# R101 watcher W1: new "Check skipped" outcomes

Ran `agent-runner plan waiting --all` on 2026-12-24. Two OUTCOME items:

- `outcome-B114`: "Ended not possible" (a find-the-cause result), not "Check skipped".
- `outcome-by-hand`: "Try these by hand", 10 manual checks, not a "Check skipped" outcome.

No OUTCOME says "Check skipped", so nothing was queued and nothing confirmed.

**Not verified**: none
