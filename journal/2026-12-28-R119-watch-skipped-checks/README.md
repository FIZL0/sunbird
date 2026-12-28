# R119 watch for skipped checks (W1): nothing queued

Date: 2026-12-28. Branch: task/R119.

What I looked at:
- `agent-runner plan waiting --all` and `agent-runner needs`.
- Two OUTCOME items: outcome-B114 ("Ended not possible", vimcord-check cursor_walk under load) and outcome-by-hand ("Try these by hand", 6 checks: 1 on iPhone, 5 anywhere).

Result:
- Neither item's text says "Check skipped", so the watcher condition did not match.
- No T task queued, no notification sent, nothing confirmed, no code changed.
- `agent-runner plan outcome-by-hand` and `agent-runner needs outcome-by-hand` do not show an item's detail, so the 6 by-hand checks were not read one by one.

## Not verified

Whether any of the 6 checks in "Try these by hand" could be automated. Their details were not readable through the commands above, and the watcher only asks about items whose text says "Check skipped".
