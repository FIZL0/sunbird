## Question

Task B79 (vimcord, Vim keys for Discord Phoenix desktop). In the DM list, once the row Discord rang last has scrolled out of view, the focus jump plus Shift+Tab, Tab rings no row. So G, g g, Ctrl-d and Return do nothing.

The fix needs a runtime call that rings a drawn DM row, or a way to scroll the DM list from the runtime. The runner reopened B79 after the research task R17 landed. Is there a usable call yet?

## What I did

- Read the research journals. The earlier B79 session reproduced the bug and filed research in commit 02dfee6.
- Read R17a, R18, R17b, R19 and R19a, and noted the open follow-ups.
- Did not re-run the reproduction. The DM list's focus code on main is unchanged since the earlier session reproduced the bug.
- Did not add a B79 check to `list_hold`. The check would fail on every run until a fix exists.
- Did task B80 first in the same session: the DM list end check now allows the list's padding. See journal/2026-12-10-B80-dm-list-end-padding.

## Findings

- R17a found no call that focuses a drawn DM row. B79 needs `Window::focus` and a drawn row's `FocusHandle`, or the active slot of `RovingState`.
- R18 (done) found a `Window::focus` candidate at +0x13af9af0. It did not find a drawn DM row's `FocusHandle`. The call step could not be done in research.
- R17b found that the DM list's wheel does not go through `wheel_glide`. Replaying a remembered list handler `this` crashed Discord. The remaining lead is GPUI's window-level input dispatch with a synthetic `ScrollWheelEvent`. It is filed as R20 (open). R17b says B79 can build on R20 if that scrolls the DM list.
- R19 and R19a did not decode `RovingState`. No clean state was reached where each j moves the ring. Discord restores the last DM, and the composer swallows keys. The redo is filed as R19a1 (open).

## Decision

B79 is blocked again. It waits on R20, the window-level wheel dispatch that R17b names. No product code changed for B79.

## Not verified

- Whether R18's `Window::focus` candidate would ring a drawn row. There is no row handle to call it with.
- Whether R20 or R19a1 will give a usable call.
- The DM list's focus behavior on the current build. The reproduction was not re-run this session.
