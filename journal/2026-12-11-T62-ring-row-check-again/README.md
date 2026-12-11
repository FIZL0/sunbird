# T62: T40's skipped check, the ring moves to a written DM row with no Down/Up key

T40 skipped this check because vimcord has no caller of the runtime's ring-row call
on main. This task asked to run it again.

## What I did

1. Searched plugins/vimcord/src for ring_row, ring-row and ringrow on main (1f54536).
   The only hits are `keymap::ring_row_after_focus` and its use in press.rs. That
   function is the Shift+Tab, Tab refocus, not the ring-row call. F47b's caller is
   still reverted (0146676).
2. Ran no live check, because there is nothing to run.

## Result

Not possible. Running the check would first mean building the reverted feature
again. R30 (journal/2026-12-10-R30-ring-row-miss) showed that the feature cannot
move a visible ring for G, or for a Friends row scrolled out of view. Its other
failure, the chain read missing (B84), is a separate task.

## Not verified

- The check itself, for the reason above.
