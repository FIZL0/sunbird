# T66: next try at the check that vimcord moves the ring to a written DM row with no Down/Up key

Result: not possible, same as T38 (journal/2026-12-11-T38-ring-row-check).

Nothing changed since T38. On this branch at 67a245b, a grep of plugins/vimcord/src for `ring_row` and `ring-row` (2026-12-11) still finds only `keymap::ring_row_after_focus` (the Shift+Tab, Tab refocus keys, defined in keymap.rs and used in press.rs). No vimcord code calls the runtime's `ui.ring-row` (wit/ui.wit:335). The runtime call still exists (crates/runtime-desktop/src/ring_slot.rs).

## What I did

- Read the T38, R30 and F47b journals.
- Grepped vimcord for ring-row use.
- No code change.

## Decision

I did not add a ring-row use to vimcord to make the check runnable. The task text makes that conditional ("if a ring-row use is wanted again"), and no person asked for one.

R30 found the call is useful only for a row that is already drawn, and only after a list redraw. A caller can learn a row's id only by walking to it with keys, and that already rings the row. So a ring-row use would duplicate what the Ctrl-d style keys and the walk already do. R30's recommendation was to keep the Down/Up walk.

Building an unwanted feature just to run a check would be the wrong way round. I also give no "next try" idea, so the run does not queue another identical try. If a person later wants a ring-row use in vimcord, that is a new feature task, and its check would be this one.

## Nearest evidence

F47a's live check (journal/2026-12-10-F47a-runtime-ring-row) saw the call alone move the ring to a drawn row within 1 s.

## Not verified

The check itself (vimcord-check: ring moves to a written DM row with no Down/Up key) was not run. Vimcord has no code that writes the ring, so there is nothing to run it on. It becomes runnable only once a feature task wires ring-row into vimcord.
