# R121 watcher W1: new 'Check skipped' outcomes (2026-12-28)

Ran `agent-runner plan waiting --all` and checked the OUTCOME items:

- outcome-B114 (vimcord-check cursor_walk, "Ended not possible"): no 'Check skipped' text.
- outcome-by-hand ("6 checks to try by hand: 1 on iPhone, 5 anywhere"): no 'Check skipped' text.

The other listed items (T112, T102, F6, T142, T144, T23, T36, T37) are not OUTCOME items. T23, T36 and T37 mention skipped checks, but they are existing tasks already waiting on a person.

Result: no task queued, no outcome confirmed, no notification sent. Same as the previous run, R120.

Tried and failed: `agent-runner plan outcome-by-hand` and `plan outcome-B114` say nothing is named that; `agent-runner needs outcome-by-hand` takes no argument.

Not verified: the 6 by-hand checks inside outcome-by-hand were not opened (the CLI shows only the summary line). The watcher rule goes by the item's text, which does not say 'Check skipped'.
