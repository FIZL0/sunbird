# R116 watcher: new 'Check skipped' outcomes

Ran `agent-runner plan waiting --all` on 2026-12-28. Two OUTCOME items:

- outcome-B114: "Ended not possible" (vimcord-check cursor_walk failed under load), not a 'Check skipped' outcome.
- outcome-by-hand: "Try these by hand", 4 checks: 1 on iPhone, 3 anywhere. Not a 'Check skipped' outcome.

No OUTCOME item says 'Check skipped', so no T task was queued, nothing was notified, and no outcome was confirmed.

Tried `agent-runner plan outcome-by-hand` and `agent-runner plan outcome-B114`: both answer "nothing named". `agent-runner needs` gives only the one-line titles.

**Not verified**: the four checks inside 'Try these by hand' were not read, so it is unknown whether any of them could run unattended. The item itself does not say 'Check skipped', which is the watcher's filter.
