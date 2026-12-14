# T65: T62's skipped check, the ring moves to a written DM row with no Down/Up key

T62 skipped this check, as T40 and F47b did before it. vimcord has no caller of
the runtime's ring-row call on main. This task asked to run it again.

## What I did

1. Searched plugins/vimcord/src for ring_row, ring-row, ringrow and move_ring on
   main (eda8926c). The only hit is `keymap::ring_row_after_focus` (keymap.rs:453)
   and its use at press.rs:151. That is the Shift+Tab, Tab refocus, not the
   ring-row call. F47b's caller is still reverted (0146676). The commits to
   press.rs since T62 (B86, B89, B93) added no ring-row caller.
2. Ran no live check, because there is nothing to run.

## Result

Not possible. This is the third time in a row (F47b, T40, T62, T65). Running the
check would first mean building the reverted feature again. R30
(journal/2026-12-10-R30-ring-row-miss) showed that the feature cannot move a
visible ring for G. So this task ends as not possible, with no further skipped
check queued. The chain of follow-ups stops here. A person can drop the check,
or ask for the feature to be rebuilt.

## Not verified

- The check itself, for the reason above.
