# R114 watcher: new 'Check skipped' outcomes

Ran `agent-runner plan waiting --all`. Two OUTCOME items:

- outcome-B114: "Ended not possible" (vimcord-check cursor_walk), not a 'Check skipped' outcome.
- outcome-by-hand: "Try these by hand: 1 check on iPhone", not a 'Check skipped' outcome.

No OUTCOME item says 'Check skipped', so no T task was queued, no outcome was confirmed, nobody was notified, and no code changed.

The other items listed (DECIDE, BLOCKED, CONFIRM) are not OUTCOME items and were left alone. Some have "skipped" in their task text, but they are outside this watcher's scope.

**Not verified**: none
