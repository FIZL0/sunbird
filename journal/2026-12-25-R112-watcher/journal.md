# R112 watcher: new 'Check skipped' outcomes

Ran `agent-runner plan waiting --all`. Two OUTCOME items:

- outcome-B114: "Ended not possible" (a failed repeat under load), not a 'Check skipped' outcome.
- outcome-by-hand: the "Try these by hand" list, not a 'Check skipped' outcome.

No OUTCOME item says 'Check skipped', so nothing was queued and no outcome was confirmed.

**Not verified**: none
