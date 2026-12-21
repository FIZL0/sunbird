# R76: audit of the fork's native hooks, and the B115 panic's cause

Result: no memory-safety bug that fires on today's builds; six latent or load-dependent faults
parked as tasks; B115 answered from its journals, with one experiment queued (R79). The full
report is outside the repo, as the task says: `~/.local/share/vimcord-audit/runtime.md`.

## What I did

- Read all of dispatch, focus, list_scroll, nudge_rows, node_row_place, row_place,
  message_cursor, pane_frames, page_jump, media_viewer, reactions/picker, wal_meta, status_bar
  and which_key in crates/runtime-desktop/src, and beside them only what a finding needed
  (modal.rs overlay detour and force_redraw, os.rs forced redraw, composer.rs Div::id detour,
  double_click.rs pane handles, shortcuts.rs key hand-over, the sigs locators of the hooks).
- Looked for: stale or unchecked pointers, wrong thread, reentry in detours, panics across FFI,
  locks held over calls into Discord, private text in logs. Tried to disprove each candidate;
  five were dropped (pane handle copies, force_redraw inside a render, locks over the scroll
  handle's `new`, the bare Div::id call, catch_unwind in message_cursor).
- Came up clean: private text in logs (the lines log addresses, counts, pixel boxes and message
  ids, never text), and locks over calls into Discord. Wrong thread: one plain read off the UI
  thread (row_place's bounds, from align-message), harmless, in the report and not filed.
- Why two parked findings do not contradict the result. B147: wal_meta runs on the plugins'
  worker thread, not in a detour, and panics only on a file that is not a healthy Phoenix cache.
  B146: no nested dispatch was ever seen (B85, T87); in B115's panic the stack has one detour
  frame, no scroll was queued, and the panic stays with the hook off, so the guard is for a case
  not seen and does not reopen dispatch.rs for B115.
- B115: read the journals of B85, R22, T87, B115 and B119, and mapped T87's frames to the
  function addresses the runtime caches for that build (addresses only, no chat data).
- Filed: R79 (high, the B115 experiment), and parked B144 (late F6 of the picker or viewer moves
  the focus), T121 (no argument-count check on the fork's detours), B148 (fixed 0x38 section
  size in focus.rs), B145 (fixed 96-byte media viewer request), B146 (queued scroll runs in a
  nested dispatch), B147 (wal_meta can panic). Noted the answer on B115.

## B115 in short

Best supported cause: Discord's own list code panics in a draw made inside a key's input
dispatch, when Ups arrive with the ring on a row not in view; Sunbird only delivers the Ups
without a frame between. dispatch.rs is ruled out: its extra call ends before the real event's
starts, the panicking frame is the real event's call (B119), and the panic stays with the hook
off (B115). Open: whether Discord alone does it. R79 settles that with `SUNBIRD_GATE_ONLY=1` and
wtype's Ups.

## Decisions

- No subagents, also not for the task texts or this journal: R74's rules, which this task takes
  over, say so. So no docs subagent. The one exception, as in R75, is the spec review `done`
  asks for, which sees only this folder's diff.
- No findings page and nothing under Needs you, as in R75: the task names the report's place,
  and the Parked list is where the person picks.
- Only the experiment is `high`; the six findings are `later`, as none crashes, loses data,
  sends wrongly or leaks on today's builds.
- B148 was first refused as a duplicate of T121 (same locator file); added with `--force` and
  `--after T121`, as it is different work.
- `plan note B115` warned that B115 is now too big for one session. Not split here: it waits on
  a person's answer.

## Not verified

- Nothing was run live: no Discord start, no vimcord-check (the task's rule).
- R2, R3, R4 are read from the locators' source, not from a Discord build that breaks them.
- Whether Discord keeps a keyed component's node across frames (node_row_place); needs the
  disassembly.
- That T87's frames lie in the functions named: the cache has start addresses, not sizes.
- macOS and Windows arms were not built.
