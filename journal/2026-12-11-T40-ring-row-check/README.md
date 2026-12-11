# T40: F47b's skipped check, the ring moves to a written DM row with no Down/Up key

F47b skipped its check, "the ring moves to a written DM row with no Down/Up
key", because the check needs a vimcord caller for the runtime's ring-row
call. This session could not run it on main: there is no caller.

## What I did

1. Read F47b's journal (journal/2026-12-10-F47b-vimcord-ring-row) and R30's
   (journal/2026-12-10-R30-ring-row-miss).
2. Searched main's vimcord code for a caller. `grep` for ring_row and
   ring-row in plugins/vimcord finds only `keymap::ring_row_after_focus`
   (the Shift+Tab, Tab refocus). That is not the call. The call itself
   remains only in the runtime's API (wit/ui.wit `ring-row`).
3. Ran no live check, since there was nothing to run.

## Result

Not possible on main. F47b built the call (commit c5eb892) and reverted it
(commit 0146676) because it moved no visible ring in three live runs.

R30 found why: the runtime's chain read misses when the page's malloc
header's flag bit flips (filed as B84). A write to the slot shows only at
Discord's next redraw. A written row that is not drawn, such as Friends
scrolled out after G, cannot be stepped from and is not scrolled to. R30
concluded the call has no use for G or g g after G, so vimcord keeps the
Down/Up walk.

Rebuilding the reverted feature only to run its check would be new feature
work outside a check task, and R30 already showed it would not move a
visible ring for G or a scrolled-out Friends row.

## Not verified

- The check itself, for the reason above.
- Whether a future ring-row caller, after B84's header mask, could pass it.
  Not tried.
